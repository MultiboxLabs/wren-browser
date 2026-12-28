// Shared E2E harness primitives: scenario/scene/step types, window/space reset
// between scenarios, tab-row and pin invariants, and deterministic DOM helpers.

import { browser, pins, spaces as spacesOfApp } from "@/ipc";
import { strings } from "@/strings";
import { closeOmnibox, pinOpenTwice, pressNewTab, tabsOf, tabWithoutRow } from "./dragging";
import { hasHeard, heardOf, onlySpace, shownOn } from "./run-spaces";
import { until } from "./wait";

/** Context passed to each E2E scenario builder. */
export type E2EContext = {
  /** Primary local HTTP server origin (`http://127.0.0.1:<port>`). */
  url: string;
  /** Secondary local HTTP server origin on another port, for cross-origin checks. */
  otherOrigin: string;
  /** The window's initial primary space ID, preserved across scenarios. */
  primarySpace: number;
};

/** One check within an E2E scene. */
export type E2EStep = {
  name: string;
  does: () => Promise<unknown>;
  /**
   * Optional reason why this check is known to fail until a planned fix lands.
   * The run passes while a marked step fails and fails once it starts passing.
   */
  fails?: string;
  /**
   * When true (default), verify `everyTabHasRow` and `noPinOpenTwice` after
   * this step completes.
   */
  checkInvariants?: boolean;
};

/** A sequence of dependent steps; a failure skips the remaining steps in the scene. */
export type E2EScene = {
  name: string;
  steps: E2EStep[];
};

/** One named E2E scenario producing one or more scenes to execute in order. */
export type E2EScenario = (context: E2EContext) => E2EScene[];

/**
 * Waits for every open tab of the run's spaces to have a row (`tabWithoutRow`).
 * A pin's tab closes a moment after its pin goes, so one without a row is
 * given that long to go.
 */
export async function everyTabHasRow() {
  let found: string | null = null;
  await until(
    async () => (found = await tabWithoutRow()) === null,
    () => `A tab is open and no sidebar has a row for it: ${found}.`,
    4000
  );
}

/** Fails if a pin is open in two spaces of the window (`pinOpenTwice`). */
export function noPinOpenTwice() {
  const found = pinOpenTwice();
  if (found !== null) throw new Error(`A pin is open in two spaces: ${found}.`);
}

/**
 * Deletes the pins of `space` (which must be shown), opens any replacement
 * tabs via `opening`, and closes the previous tabs so its Browser stays alive.
 */
export async function emptied(space: number, opening = async () => {}) {
  const kept = await pins.list(space);
  // A favourite belongs to every space of its profile, so another space may have deleted it.
  for (const pin of [...kept.favorites, ...kept.pinned]) await pins.delete(pin.id).catch(() => {});
  const old = tabsOf(space);
  await opening();
  // A pin's tab closed with its pin.
  for (const tab of old) await browser.close(tab.id).catch(() => {});
}

/**
 * Resets the window back to a single clean primary space with one still tab
 * open and no pins or extra spaces left over from an earlier scenario.
 */
export async function resetWindow(primarySpace: number, url: string) {
  closeOmnibox();
  await shownOn(primarySpace);

  const listed = await spacesOfApp.list();
  for (const entry of listed) {
    if (entry.id !== primarySpace) await spacesOfApp.delete(entry.id);
  }
  onlySpace(primarySpace);

  await until(
    () => hasHeard(primarySpace),
    () => "The page has no tabs of the window's primary space."
  );

  await emptied(primarySpace, async () => {
    await browser.open(`${url}/still/0`);
  });

  const listedTabs = () => (heardOf(primarySpace)?.tabs ?? []).filter((tab) => tab.role === "listed");
  await until(
    () => {
      const [first, ...rest] = listedTabs();
      // TODO(Wren Runtime): wait for `!first.loading` too, once an update of
      // the runtime mends it: after `sidebar-drags`, the tab goes on saying
      // that it loads.
      return first?.url === `${url}/still/0` && rest.length === 0;
    },
    () => {
      const found = listedTabs().map((tab) => tab.url);
      return `The primary space did not reset to a single clean tab. It has: ${found.join("; ") || "no tab"}.`;
    }
  );
  await everyTabHasRow();
  noPinOpenTwice();
  closeOmnibox();
}

/**
 * Sets a React controlled `<input>`'s value through its native descriptor
 * setter and fires a bubbling `input` event so React's `onChange` runs.
 */
export function setInputValue(input: HTMLInputElement, value: string) {
  const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")?.set;
  if (!setter) throw new Error("HTMLInputElement.value has no setter.");
  setter.call(input, value);
  input.dispatchEvent(new Event("input", { bubbles: true }));
}

/** The open omnibox's field, once text can be typed in it. */
export function omniboxInput() {
  const input = document.querySelector<HTMLInputElement>(`input[aria-label="${strings.address.omnibox.label}"]`);
  return input?.readOnly ? null : input;
}

/** Opens the omnibox for a new tab by the New Tab row, and answers its field once text can be typed in it. */
export function openOmnibox() {
  pressNewTab();
  return until(omniboxInput, () => "The omnibox did not open.");
}

/** The rows the open omnibox draws: those of its list in sight. */
export const omniboxRows = () => [...document.querySelectorAll<HTMLElement>('#omnibox-list [role="option"]')];

/** Dispatches a bubbling cancelable keydown event on `target`. */
export function dispatchKey(
  target: EventTarget,
  key: string,
  modifiers: { metaKey?: boolean; shiftKey?: boolean; ctrlKey?: boolean; altKey?: boolean } = {}
) {
  target.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...modifiers }));
}
