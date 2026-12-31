// What is wrong with the windows, by the main process's own rules: those of
// src/main/features/tabs/README.md and features/windows/README.md. One that
// shows for a moment, as while a Browser opens or gets its placeholder back,
// is no bug, and one that stays is.

import type { VisualisedBrowser, VisualisedWindow } from "@/ipc";
import { browserKey, browserName, tabKey, tabName } from "./tree";

/** `node` is the key of what it is about. */
export type Problem = { node: string; text: string };

export const findProblems = (windows: readonly VisualisedWindow[]): Problem[] =>
  windows.flatMap((window) => window.browsers.flatMap((browser) => problemsOf(window.kind, browser)));

function problemsOf(shownIn: VisualisedWindow["kind"], browser: VisualisedBrowser): Problem[] {
  const node = browserKey(browser);
  const name = browserName(browser);
  const problems: Problem[] = [];
  const { tabs } = browser;

  if (shownIn === "missing") problems.push({ node, text: `No window shows Browser #${browser.id}, ${name}` });
  if (tabs.length > 0 && !tabs.some(({ active }) => active)) problems.push({ node, text: `${name} has no active tab` });

  const placeholders = tabs.filter(({ role }) => role === "placeholder");
  if (shownIn === "tabbed") {
    if (placeholders.length !== 1)
      problems.push({
        node,
        text: `${name} has ${placeholders.length || "no"} placeholder${placeholders.length > 1 ? "s" : ""}`
      });
    else if (tabs[0] !== placeholders[0])
      problems.push({ node: tabKey(placeholders[0]), text: `${name}’s placeholder isn’t first` });
  }

  for (const tab of tabs) {
    // Undocked DevTools and a Browser with no window have no roles to keep.
    if (tab.pinned !== tab.expectsPinned && (shownIn === "tabbed" || shownIn === "miniWren"))
      problems.push({
        node: tabKey(tab),
        text: `“${tabName(tab)}” is ${tab.role}, but ${tab.pinned ? "pinned" : "not pinned"} in Chromium`
      });
    if (tab.role === "peek" && !tabs.some(({ id }) => id === tab.behind))
      problems.push({ node: tabKey(tab), text: `“${tabName(tab)}” is a peek with no tab behind it` });
  }
  return problems;
}
