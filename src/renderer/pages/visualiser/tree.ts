// The tree the visualiser draws: windows, the Browsers in each, and their
// tabs. Each of them is a node, with a key of its own.

import type { VisualisedBrowser, VisualisedTab, VisualisedWindow } from "@/ipc";

export type Node =
  | { kind: "window"; window: VisualisedWindow }
  | { kind: "browser"; browser: VisualisedBrowser }
  | { kind: "tab"; tab: VisualisedTab };

export const windowKey = ({ id }: Pick<VisualisedWindow, "id">) => `window:${id}`;
export const browserKey = ({ id }: Pick<VisualisedBrowser, "id">) => `browser:${id}`;
export const tabKey = ({ id }: Pick<VisualisedTab, "id">) => `tab:${id}`;

const WINDOW_NAMES: Record<VisualisedWindow["kind"], string> = {
  tabbed: "Window",
  miniWren: "Mini Wren",
  devTools: "DevTools",
  missing: "No window"
};

export const windowName = ({ id, kind }: VisualisedWindow) =>
  kind === "tabbed" || kind === "miniWren" ? `${WINDOW_NAMES[kind]} ${id}` : WINDOW_NAMES[kind];

/** What it is for: its space, or else its profile. */
export const browserName = ({ spaceName, profile, offTheRecord, id }: VisualisedBrowser) =>
  spaceName ?? (offTheRecord ? "Incognito" : (profile ?? `Browser ${id}`));

export const tabName = ({ title, url }: VisualisedTab) => title || url || "Untitled";

/** "1 tab", "2 tabs". */
export const counted = (count: number, what: string) => `${count} ${what}${count === 1 ? "" : "s"}`;

/** Every node by its key. */
export function nodesOf(windows: readonly VisualisedWindow[]) {
  const nodes = new Map<string, Node>();
  for (const window of windows) {
    nodes.set(windowKey(window), { kind: "window", window });
    for (const browser of window.browsers) {
      nodes.set(browserKey(browser), { kind: "browser", browser });
      for (const tab of browser.tabs) nodes.set(tabKey(tab), { kind: "tab", tab });
    }
  }
  return nodes;
}

/** The keys of what node `key` is under, its window first. */
export function above(windows: readonly VisualisedWindow[], key: string): string[] {
  for (const window of windows) {
    for (const browser of window.browsers) {
      if (browserKey(browser) === key) return [windowKey(window)];
      if (browser.tabs.some((tab) => tabKey(tab) === key)) return [windowKey(window), browserKey(browser)];
    }
  }
  return [];
}

/**
 * The windows with only what `query` finds: tabs by their title, address, role
 * or ID, each under its Browser and window, and a Browser or a window found by
 * its name, with all that is in it.
 */
export function search(windows: readonly VisualisedWindow[], query: string): readonly VisualisedWindow[] {
  const wanted = query.trim().toLowerCase();
  if (!wanted) return windows;
  const found = (...texts: (string | number | null)[]) =>
    texts.some((text) => text !== null && String(text).toLowerCase().includes(wanted));
  return windows.flatMap((window) => {
    if (found(windowName(window))) return [window];
    const browsers = window.browsers.flatMap((browser) => {
      if (found(browserName(browser), browser.profile, browser.id)) return [browser];
      const tabs = browser.tabs.filter(({ title, url, role, id }) => found(title, url, role, id));
      return tabs.length ? [{ ...browser, tabs }] : [];
    });
    return browsers.length ? [{ ...window, browsers }] : [];
  });
}
