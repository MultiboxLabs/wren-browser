// The window's tabs, as the page draws them: each of its Browsers' tabs, in
// order, with their groups, splits, open pins and peeks. The page asks once,
// and hears what changed of each Browser's (src/main/ipc/tabs.rs): the tabs
// that changed, or which tab is active, or the whole list again when its
// structure or order changed. The calls that act on tabs are in browser.ts.

import type { Tabs, TabsActiveChanged, TabsChanged, TabsLink, TabsPeek, TabsTab } from "./types.generated";

/** A tab as the sidebar draws it. */
export type BrowserTab = TabsTab;

/** The tabs of one of the window's Browsers, in its order, and which is active. */
export type BrowserTabs = Tabs;

export type { TabsChanged };

/** Another tab of one of the window's Browsers became active, the order of its tabs as it was. */
export type ActiveChanged = TabsActiveChanged;

/** A pin open in the Browser: its tab, or a split pin's two, and whether each is away from the pin's page. */
export type PinLink = TabsLink;

/**
 * A peek, drawn in front of `behind`, the tab that opened it, until it is
 * closed, expanded or split (peeks.ts); and `from`, where the pointer was
 * over the window's page as it came, in points from its top left (null if
 * beyond it), which it grows out of.
 */
export type Peek = TabsPeek;

export const tabs = {
  /** The tabs of each of the window's Browsers; `onList` hears each one's again as its structure or order changes. */
  list: () => wren.invoke<BrowserTabs[]>("browser.tabs"),
  onList: (listener: (tabs: BrowserTabs) => void) => wren.on<BrowserTabs>("browser.tabs", listener),
  /** Hears tabs whose fields changed. */
  onChanged: (listener: (changed: TabsChanged) => void) => wren.on<TabsChanged>("browser.tabsChanged", listener),
  /** Hears another tab become active. */
  onActive: (listener: (changed: ActiveChanged) => void) => wren.on<ActiveChanged>("browser.activeChanged", listener)
};
