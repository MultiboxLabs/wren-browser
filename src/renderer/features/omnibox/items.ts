// What the omnibox lists, and what choosing a row does. While nothing is
// typed (an empty field, or the address it opened on), the window's tabs
// come first, the active one at the top: Chromium suggests little
// or nothing for an untouched field. Otherwise the list is Chromium's.

import {
  type BrowserTab,
  browser,
  type BangDisposition,
  type OmniboxTarget,
  type OpenDisposition,
  omnibox,
  type Suggestion,
  type Suggestions
} from "@/ipc";
import type { BangMatch } from "./bangs";
import { modifiersOf } from "@/utils/shortcut";

/** What a row says of one of the window's tabs. */
export type OmniboxTab = Pick<BrowserTab, "id" | "title" | "url" | "favicon">;

/**
 * A row of the list: the bang typed, one of the window's tabs, or one of
 * Chromium's suggestions, by its index in Chromium's set.
 */
export type OmniboxItem =
  | { type: "bang"; bang: BangMatch }
  | { type: "tab"; tab: OmniboxTab; current: boolean }
  | { type: "suggestion"; suggestion: Suggestion; index: number };

/** The window's tabs, and which is active. */
export type OmniboxTabs = { list: OmniboxTab[]; active?: number };

/**
 * The list: Chromium's suggestions, after the bang typed (`bang`); and while nothing is typed (`idle`), the tabs before them,
 * the active one first, and none of Chromium's for a page already open in
 * one.
 */
export function itemsOf(
  suggestions: Suggestions | null,
  idle: boolean,
  tabs: OmniboxTabs,
  bang: BangMatch | null
): OmniboxItem[] {
  const suggested = (suggestions?.suggestions ?? []).map((suggestion): OmniboxItem => ({
    type: "suggestion",
    suggestion,
    index: suggestion.index
  }));
  if (!idle) return bang ? [{ type: "bang", bang }, ...suggested] : suggested;
  const active = tabs.list.filter((tab) => tab.id === tabs.active);
  const rest = tabs.list.filter((tab) => tab.id !== tabs.active);
  return [
    ...[...active, ...rest].map((tab): OmniboxItem => ({ type: "tab", tab, current: tab.id === tabs.active })),
    ...suggested.filter((item) => item.type === "suggestion" && !item.suggestion.hasTab)
  ];
}

/** The row Return opens before the user moves: the first while nothing is typed; otherwise Chromium's default, or else the first. */
export function defaultIndex(items: OmniboxItem[], idle: boolean) {
  if (idle || items[0]?.type === "bang") return 0;
  return Math.max(
    0,
    items.findIndex((item) => item.type === "suggestion" && item.suggestion.isDefault)
  );
}

/** What the field shows while a row is selected with the keys. */
export function fillOf(item: OmniboxItem) {
  if (item.type === "bang") return item.bang.text;
  return item.type === "tab" ? item.tab.url : item.suggestion.fill;
}

/** The row switches to a tab rather than opening anything. */
export const switchesToTab = (item: OmniboxItem, target: OmniboxTarget) =>
  item.type === "tab" || (item.type === "suggestion" && dispositionFor(item.suggestion, target) === "switch");

/**
 * Where the user asked for a row to open, besides the omnibox's own target:
 * ⌥ or ⇧⌘ for a new tab, ⌘ for one behind the active tab, ⇧ for a new window.
 */
export type OpenHow = "default" | "new-tab" | "background-tab" | "new-window";

/** The row does something of Wren's rather than opening a page, as Chromium's own pedals do. */
const isAppPedal = (item: OmniboxItem) => item.type === "suggestion" && item.suggestion.kind === "app-pedal";

/** How a row opens once `how` is asked: a pedal of Wren's has no page to put in a new tab, a window or behind the active tab. */
export const howOpens = (item: OmniboxItem, how: OpenHow): OpenHow => (isAppPedal(item) ? "default" : how);

/** The `OpenHow` of the modifiers held as a row is chosen, with Return or a click. */
export function openHowOf(
  event: { metaKey: boolean; ctrlKey?: boolean; altKey: boolean; shiftKey: boolean },
  mac?: boolean
): OpenHow {
  const { primary } = modifiersOf(
    { metaKey: event.metaKey, ctrlKey: event.ctrlKey ?? false, altKey: event.altKey, shiftKey: event.shiftKey },
    mac
  );
  if (primary) return event.shiftKey ? "new-tab" : "background-tab";
  if (event.shiftKey) return "new-window";
  return event.altKey ? "new-tab" : "default";
}

/**
 * How a suggestion opens: in a new window or a tab behind the active one if
 * `how` says so; otherwise an open tab's switches to it; otherwise in a new
 * tab or the active one, as `target` (or `how`) says. Any other suggestion
 * opens its page, though it is open in a tab already, as what was typed asks.
 *
 * TODO: decide how switch to tab works once something is typed. A
 * suggestion whose page is open in a tab (`hasTab`) has no way to switch to
 * it now; Chrome puts a "Switch to this tab" button on its row.
 */
export function dispositionFor(
  suggestion: Suggestion,
  target: OmniboxTarget,
  how: OpenHow = "default"
): OpenDisposition {
  if (how === "new-window" || how === "background-tab") return how;
  if (isOpenTab(suggestion)) return "switch";
  return target === "current" && how === "new-tab" ? "new-tab" : target;
}

/** The suggestion is one of the window's tabs, which choosing it switches to. */
export const isOpenTab = (suggestion: Suggestion) => suggestion.hasTab && suggestion.kind === "open-tab";

/** Where a bang opens: a new window is a new tab, as a bang has no suggestion to ask Chromium to open. */
export function bangDisposition(target: OmniboxTarget, how: OpenHow): BangDisposition {
  if (how === "background-tab") return how;
  return target === "current" && how !== "default" ? "new-tab" : target;
}

/** Chromium can forget the row: a page visited, or a search made before. */
export const isDeletable = (item: OmniboxItem) => item.type === "suggestion" && item.suggestion.deletable;

/**
 * Deletes an `isDeletable` row's suggestion from where Chromium keeps it, as
 * Chrome's X does; the list without it follows. `result` is the set it was
 * read from, so a list that has changed since loses nothing else.
 */
export async function deleteItem(item: OmniboxItem, result: string | undefined) {
  if (item.type !== "suggestion" || result === undefined) return;
  await omnibox.delete(result, item.index);
}

/**
 * Opens a row, settled once it is open and, unless it opens behind the active
 * tab, the omnibox closed. A suggestion
 * opens as Chrome opens it, so history and search engines learn from it;
 * `result` is the set it was read from. A tab is switched to; the active
 * one's address, untouched, loads again, as Return does in Chrome's field.
 * Nothing opens behind the active tab from a tab's row: it is open already.
 */
export function openItem(item: OmniboxItem, result: string | undefined, target: OmniboxTarget, how: OpenHow) {
  if (item.type === "bang") return omnibox.navigate(item.bang.url, bangDisposition(target, how));
  if (item.type === "suggestion") {
    return result === undefined
      ? how === "background-tab"
        ? Promise.resolve()
        : omnibox.close()
      : omnibox.open(result, item.index, dispositionFor(item.suggestion, target, how));
  }
  const { tab } = item;
  if (how === "background-tab") return Promise.resolve();
  const shown =
    typeof tab.id !== "number"
      ? Promise.resolve(null)
      : item.current && target === "current"
        ? browser.reload()
        : browser.activate(tab.id);
  return shown.finally(omnibox.close);
}
