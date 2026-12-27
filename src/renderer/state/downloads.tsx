// The downloads the window lists, the shelf's and the Library's, and the
// Library button's indicator, as the app last said (`downloads`): kept
// once for the whole window, each in a context of its own, so what reads one
// is not drawn again as another changes. A download's progress changes the
// history's one item, and the rest stay the objects they were.

import { createContext, type ReactNode, useContext, useEffect, useState } from "react";
import { type Download, type DownloadIndicator, downloads, follow, hasApp, iconUrl, noBrowserYet } from "@/ipc";
import { logFailureThen } from "@/utils/log";

const ListContext = createContext<Download[]>([]);
const HistoryContext = createContext<Download[]>([]);
const IndicatorContext = createContext<DownloadIndicator | null>(null);

export function DownloadsProvider({ children }: { children: ReactNode }) {
  const [list, setList] = useState<Download[]>([]);
  const [history, setHistory] = useState<Download[]>([]);
  const [indicator, setIndicator] = useState<DownloadIndicator | null>(null);
  useEffect(() => (hasApp ? follow(downloads.list, downloads.onList, setList, noBrowserYet) : undefined), []);
  useEffect(() => (hasApp ? follow(downloads.history, downloads.onHistory, setHistory, noBrowserYet) : undefined), []);
  useEffect(
    () =>
      hasApp
        ? downloads.onHistoryChanged((changed) => setHistory((history) => withChanged(history, changed)))
        : undefined,
    []
  );
  useEffect(
    () => (hasApp ? follow(downloads.indicator, downloads.onIndicator, setIndicator, noBrowserYet) : undefined),
    []
  );
  return (
    <ListContext value={list}>
      <HistoryContext value={history}>
        <IndicatorContext value={indicator}>{children}</IndicatorContext>
      </HistoryContext>
    </ListContext>
  );
}

/** `history` with each of `changed` in place of the download of its ID. */
function withChanged(history: Download[], changed: Download[]) {
  const byId = new Map(changed.map((download) => [download.id, download]));
  return history.map((download) => byId.get(download.id) ?? download);
}

/** The downloads the window's shelf lists, Chrome's bubble's. */
export const useDownloads = () => useContext(ListContext);

/** The downloads the window's Library lists: the whole history. */
export const useDownloadHistory = () => useContext(HistoryContext);

/** The Library button's indicator; null while no download runs. */
export const useDownloadIndicator = () => useContext(IndicatorContext);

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
