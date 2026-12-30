// The pages of a shot: bringing one to the front, and having the script wait
// until some are still (scripts/shots/devtools.ts).

import { appWindow, browser, perf, type Pin, pins } from "@/ipc";
import { type PerfEntry, report, type ShotConfig } from "@/perf/run-data";
import { heardOf, shownOn } from "@/e2e/run-spaces";
import { tabsOf } from "@/e2e/dragging";
import { until } from "@/e2e/wait";
import { PLAYED_EVENT, samePage, SETTLED_EVENT, TURN_EVENT } from "./catalog";

/** How long the script may take to have pages still. */
const SETTLE_TIMEOUT_MS = 60_000;

/** Every pin of `kept` but the folders, those in folders too. */
export const flat = (kept: Pin[]): Pin[] => kept.flatMap((pin) => (pin.kind === "folder" ? flat(pin.items) : [pin]));

/** Brings the pin or the tab opened on `url` to the front of `space`, and answers its tab's ID. */
export async function bringForward(space: number, url: string) {
  await shownOn(space);
  const kept = await pins.list(space);
  const pin = [...kept.favorites, ...flat(kept.pinned)].find(
    (pin) => pin.kind === "tab" && samePage(pin.page.url, url)
  );
  const id = await until(
    () =>
      pin
        ? heardOf(space)?.links.find((link) => link.pin === pin.id)?.tabs[0]
        : tabsOf(space).find((tab) => samePage(tab.url, url))?.id,
    () => `No tab or pin is on ${url}.`
  );
  await browser.activate(id);
  await until(
    () => heardOf(space)?.active === id,
    () => `${url} did not come to the front.`
  );
  return id;
}

let started = false;

/**
 * Starts a page's part in the shot, once, and reports what goes wrong. From
 * the dev server, as with --platform, React's strict mode runs an effect
 * twice, and a shot opened twice has two of everything.
 */
export function startOnce(open: () => Promise<void>) {
  if (started) return;
  started = true;
  open().catch((error) => report({ kind: "failed", error: String(error) }));
}

/** Puts this page's window in the middle of the shot's room, at `size` in points. */
export const place = ([width, height]: [width: number, height: number], { room }: ShotConfig) =>
  perf.place({
    x: Math.round(room.x + (room.width - width) / 2),
    y: Math.round(room.y + (room.height - height) / 2),
    width,
    height
  });

/** Waits for the window to be in use: out of use, it is drawn flat, and its menus and searches close. */
export const inUse = () =>
  until(appWindow.active, () => "Wren went out of use. Leave it in front until the shots are taken.");

/** Reports `entry` to the script and waits for `event` on the window. */
async function askScript(entry: PerfEntry, event: string, timeoutMessage: string) {
  const answered = new Promise<void>((resolve, reject) => {
    const timer = window.setTimeout(() => reject(new Error(timeoutMessage)), SETTLE_TIMEOUT_MS);
    const done = () => {
      window.clearTimeout(timer);
      resolve();
    };
    window.addEventListener(event, done, { once: true });
  });
  await report(entry);
  await answered;
}

/** Has the script wait until the pages on `urls`, which show, have all they show, scrolled as the shot says. */
export async function still(urls: string[]) {
  await askScript({ kind: "settle", urls }, SETTLED_EVENT, `These pages were never still: ${urls.join(", ")}.`);
  // All that shows has come. A site that goes on loading would keep the
  // loading bar moving, and the window never still.
  const { space, active } = await frontTab();
  if (tabsOf(space).some((tab) => tab.id === active && tab.loading)) await browser.stop();
}

/** Has the script start media playback on `urls` via DevTools, then answers once playing. */
export function playMedia(urls: string[]) {
  return askScript({ kind: "play", urls }, PLAYED_EVENT, `Media never started on: ${urls.join(", ")}.`);
}

/**
 * Waits behind the other windows for this shot's turn in front: shots load
 * together, and are captured one at a time.
 */
export async function turn() {
  // However long the others take.
  const come = new Promise<void>((resolve) => window.addEventListener(TURN_EVENT, () => resolve(), { once: true }));
  await report({ kind: "prepared" });
  await come;
  await inUse();
}

/** The space the window shows, and its active tab. */
async function frontTab() {
  const shown = await appWindow.space();
  if (shown?.kind !== "space") throw new Error("The window is on no space.");
  return { space: shown.id, active: heardOf(shown.id)?.active };
}
