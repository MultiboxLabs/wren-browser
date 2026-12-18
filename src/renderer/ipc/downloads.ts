import type {
  DownloadsAction,
  DownloadsIndicator,
  DownloadsItem,
  DownloadsPerform,
  DownloadsStarted,
  IpcMenuAt
} from "./types.generated";

/** A download, as the app lists it. */
export type Download = DownloadsItem;

/** What may be done to a download, as Chrome's bubble offers it. */
export type DownloadAction = DownloadsAction;

/** The Library button's indicator, while downloads run. */
export type DownloadIndicator = DownloadsIndicator;

/** A download that has started in the window the user is in. */
export type DownloadStarted = DownloadsStarted;

export const downloads = {
  /** The downloads the shelf lists, Chrome's bubble's (the last 24 hours, at most 30): on the record every open profile's, off it its own; each profile's in progress first, then paused, then the rest, newest first. */
  list: () => wren.invoke<Download[]>("downloads.list"),
  onList: (listener: (list: Download[]) => void) => wren.on<Download[]>("downloads.list", listener),
  /** The downloads the Library lists: the same profiles' whole history, as chrome://downloads has it, each profile's newest first. */
  history: () => wren.invoke<Download[]>("downloads.history"),
  onHistory: (listener: (history: Download[]) => void) => wren.on<Download[]>("downloads.history", listener),
  /** Hears downloads of the history whose progress or state changed, each whole, while the history's list stays as it was. */
  onHistoryChanged: (listener: (changed: Download[]) => void) =>
    wren.on<Download[]>("downloads.historyChanged", listener),
  /** Null while no download runs. */
  indicator: () => wren.invoke<DownloadIndicator | null>("downloads.indicator"),
  onIndicator: (listener: (indicator: DownloadIndicator | null) => void) =>
    wren.on<DownloadIndicator | null>("downloads.indicator", listener),
  /** Each download that starts in the window the user is in, after the list that has it. */
  onStarted: (listener: (started: DownloadStarted) => void) => wren.on<DownloadStarted>("downloads.started", listener),
  /** The ID its thumbnail is served by (`iconUrl`): its file's once done, else its type's icon; null for none. */
  thumbnail: (id: string) => wren.invoke<string | null>("downloads.thumbnail", id),
  /** One of the download's `actions`. */
  perform: (id: string, action: DownloadAction) =>
    wren.invoke<null>("downloads.perform", { id, action } satisfies DownloadsPerform),
  /** Shows the download's context menu at a point in the page; the app does what is chosen, then answers with its ID. */
  menu: (id: string, x: number, y: number) =>
    wren.invoke<string | null>("downloads.menu", { id, x, y } satisfies IpcMenuAt<string>),
  /** All downloads are done, and the shelf shows them for a few seconds, as Chrome's bubble does; answer `shelfDone` as it goes. */
  onShowShelf: (listener: () => void) => wren.on<null>("downloads.showShelf", listener),
  /** The shelf `onShowShelf` showed has gone. */
  shelfDone: () => wren.invoke<null>("downloads.shelfDone"),
  /** Opens the Library at the downloads, at the one with this ID if one is named. */
  onReveal: (listener: (id: string | null) => void) => wren.on<string | null>("downloads.reveal", listener)
};
