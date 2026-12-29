// The downloads the window lists, the shelf's and the Library's, and the
// Library button's indicator, as the app last said (`downloads`), each kept
// on its own, so what reads one is not drawn again as another changes. A
// download's progress changes the history's one item, and the rest stay the
// objects they were.

import { useEffect, useState } from "react";
import { type Download, type DownloadIndicator, downloads, follow, hasApp, iconUrl, noBrowserYet } from "@/ipc";
import { logFailure, logFailureThen } from "@/utils/log";
import { appValue, kept, useKept } from "./app-value";
import { useWindowActive } from "./window";

/** The downloads the window's shelf lists, Chrome's bubble's. */
export const useDownloads = () => useKept(shelf);

const shelf = appValue<Download[]>({
  ask: downloads.list,
  listen: downloads.onList,
  initial: [],
  failed: noBrowserYet
});

/** The Library button's indicator; null while no download runs. */
export const useDownloadIndicator = () => useKept(indicator);

const indicator = appValue<DownloadIndicator | null>({
  ask: downloads.indicator,
  listen: downloads.onIndicator,
  initial: null,
  failed: noBrowserYet
});

/** The downloads the window's Library lists: the whole history. */
export const useDownloadHistory = () => useKept(history);

// Not an `appValue`: a message can also say what changed of it, which is no
// newer whole for the first answer to give way to.
const history = kept<Download[]>([]);

/**
 * Follows the history while a browser window shows, so the Library has it as
 * it opens. A Mini Wren has no Library, and never asks.
 */
export function useFollowDownloadHistory() {
  useEffect(() => {
    if (!hasApp) return;
    const stops = [
      follow(downloads.history, downloads.onHistory, history.set, noBrowserYet),
      downloads.onHistoryChanged((changed) => history.set(withChanged(history.get(), changed)))
    ];
    return () => stops.forEach((stop) => stop());
  }, []);
}

/**
 * Has the app look for downloads whose files were moved or deleted, as a list
 * of them shows and as the user comes back to it from another app, where they
 * may have done so. Chromium doesn't watch the files.
 */
export function useCheckDownloadFiles(shown: boolean) {
  const active = useWindowActive();
  useEffect(() => {
    if (shown && active && hasApp) downloads.checkFiles().catch(logFailure);
  }, [shown, active]);
}

/** `history` with each of `changed` in place of the download of its ID. */
export function withChanged(history: Download[], changed: Download[]) {
  const byId = new Map(changed.map((download) => [download.id, download]));
  return history.map((download) => byId.get(download.id) ?? download);
}

/** Whether it runs still, paused or not. */
export const isRunning = (download: Download) => download.status === "inProgress";

/** When it last changed: as it ended, or else as it started. */
export const lastChanged = (download: Download) => download.ended ?? download.started;

/** For `sort`: those that run first, then the rest, newest first. */
export const newestFirst = (a: Download, b: Download) =>
  Number(isRunning(b)) - Number(isRunning(a)) || lastChanged(b) - lastChanged(a);

// Each download's thumbnail, by what it was drawn for, kept for every part
// of the window that shows it. One the app failed to answer is asked again.
const thumbnails = new Map<string, Promise<string | null>>();

/**
 * The URL of a download's thumbnail: its file's once it is done, or else
 * its type's icon. Undefined while it is asked for, null if there is none.
 */
export function useDownloadThumbnail(download: Download) {
  // Done, the file has a thumbnail of its own; moved or deleted, it is gone.
  const key = `${download.id}:${download.status === "done"}:${download.fileRemoved}`;
  const [shown, setShown] = useState<{ key: string; url: string | null }>();
  useEffect(() => {
    if (!hasApp) return;
    let asked = thumbnails.get(key);
    if (!asked) {
      asked = downloads.thumbnail(download.id).catch(
        logFailureThen(() => {
          thumbnails.delete(key);
          return null;
        })
      );
      thumbnails.set(key, asked);
    }
    let current = true;
    asked.then((id) => current && setShown({ key, url: id === null ? null : iconUrl(id) }));
    return () => {
      current = false;
    };
  }, [key]);
  return shown?.key === key ? shown.url : undefined;
}
