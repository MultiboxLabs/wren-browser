// The calls that act on the window's tabs, and what the app says of a tab
// beside the list: the link under the pointer, its picture, the colour along
// its page's top and the pages of its history. The tabs themselves, as the
// page draws them, are in tabs.ts, and what moves them in items.ts.

/** The address of the link under the pointer in a tab's page, or of the link with the keyboard; null for none. */
export type TabStatus = { tab: number; link: string | null };

/** A new picture of a tab's page: the ID it is served at (`previewUrl`). */
export type TabPreviewChanged = { tab: number; preview: string };

/** The colour along the top of a tab's page, as "#rrggbb". */
export type TabTopColour = { tab: number; colour: string };

/** Which way from the page a tab is on. */
export type Way = "back" | "forward";

/** A page Back or Forward leads to. */
export type HistoryPage = {
  /** Its entry in the tab's history; null for the page of the tab that opened this one, which `browser.back` returns to. */
  entry: string | null;
  title: string;
  url: string;
  /** Its favicon's icon ID (`iconUrl`), or null for none. */
  favicon: string | null;
};

/** Where a page of a tab's history opens: in the tab, or in a copy of it after it, shown or behind the active tab. */
export type OpenIn = "current" | "new-tab" | "background-tab";

export const browser = {
  /** The address of the link under the pointer in a tab's page, or null. */
  status: (id: number) => wren.invoke<string | null>("tab.status", id),
  /** Hears a tab's link under the pointer change; a tab its Browser does not show has none. */
  onStatus: (listener: (status: TabStatus) => void) => wren.on<TabStatus>("tab.status", listener),
  /** A tab on an address, at the top. */
  open: (url: string) => wren.invoke<null>("tabs.open", url),
  /** Puts the active tab's address on the clipboard. */
  copyLink: () => wren.invoke<null>("tabs.copyLink"),
  activate: (id: number) => wren.invoke<null>("tabs.activate", id),
  /** The tab used last before tab `id`, of those shown as tabs, not a peek; null if it is the only one. */
  usedBefore: (id: number) => wren.invoke<number | null>("tabs.usedBefore", id),
  /** A picture of the tab's page as the app has it now: the ID it is served at (`previewUrl`), or null for none. One that may be out of date, or none, is taken again, and `onPreviewChanged` says once it is. */
  preview: (id: number) => wren.invoke<string | null>("tabs.preview", id),
  /** A new picture of a tab's page, taken as `preview` asked. */
  onPreviewChanged: (listener: (changed: TabPreviewChanged) => void) =>
    wren.on<TabPreviewChanged>("tabs.previewChanged", listener),
  /** Follows the colour along the top of the tab's page, or stops; `onTopColour` says it, soon after and as it changes. */
  followTopColour: (id: number, follow: boolean) => wren.invoke<null>("tabs.followTopColour", { id, follow }),
  onTopColour: (listener: (top: TabTopColour) => void) => wren.on<TabTopColour>("tabs.topColour", listener),
  close: (id: number) => wren.invoke<null>("tabs.close", id),
  /** Closes the tab and the other of its split, if it is in one. */
  closeRow: (id: number) => wren.invoke<null>("tabs.closeRow", id),
  /** Closes the list's tabs but the active one, or the active one when it is the only one; the pins stay. */
  clear: () => wren.invoke<null>("tabs.clear"),
  setMuted: (id: number, muted: boolean) => wren.invoke<null>("tabs.setMuted", { id, muted }),
  /**
   * Back, forward, reload and stop act on the active tab. Back with nothing
   * to go back to closes the tab and returns to the tab that opened it.
   */
  back: () => wren.invoke<null>("tabs.back"),
  forward: () => wren.invoke<null>("tabs.forward"),
  /** The pages back or forward from the one tab `id` is on, the nearest first. */
  history: (id: number, way: Way) => wren.invoke<HistoryPage[]>("tabs.history", { id, way }),
  /** Goes to an entry of tab `id`'s history, or opens it as `openIn` says. A Mini Wren always goes there itself. */
  goTo: (id: number, entry: string, openIn: OpenIn) => wren.invoke<null>("tabs.goTo", { id, entry, openIn }),
  reload: () => wren.invoke<null>("tabs.reload"),
  stop: () => wren.invoke<null>("tabs.stop")
};
