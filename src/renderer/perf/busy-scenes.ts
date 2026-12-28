// The scenes of the performance run (run.tsx) that need all its tabs open, as
// what they cost grows with how many there are: gliding between two spaces,
// opening the omnibox and typing in it, pinned pages whose titles keep
// changing, and closing tabs one after another. Each is run as a scene of the
// run (marks.ts).

import { pressNewTab } from "@/e2e/dragging";
import { dispatchKey, omniboxInput, omniboxRows, setInputValue } from "@/e2e/harness";
import { browser, items, pins } from "@/ipc";
import type { BusyResults } from "./budgets";
import { countFrames, framePainted, frameWhere, sleep, stats } from "./frames";
import { scene } from "./marks";
import { gliding } from "./still-scenes";
import { current, until } from "./watched";

// How many times the omnibox is opened, and what is typed in it each time.
const OPENINGS = 8;
const TYPED = "tab 12";
// How many pages are pinned, and how long their titles are watched.
const PINNED = 8;
const PINNED_MS = 4000;
// How many tabs are closed.
const CLOSED = 30;

/** Runs the busy scenes, on a display that draws a frame every `interval` ms, with the run's tabs open and its pages at `url`. */
export async function busyScenes(url: string, interval: number): Promise<BusyResults> {
  const glide = await gliding("glide-busy", interval);
  const omnibox = await scene("omnibox", openingOmnibox);
  const pinned = await watchingPins(url, interval);
  const close = await scene("close", () => closing(interval));
  return { glide, omnibox, pinned, close };
}

/**
 * Opens the omnibox by the New Tab row, types in it and closes it, timing each
 * from the press or the key to its frame.
 */
async function openingOmnibox() {
  const opened: number[] = [];
  const typed: number[] = [];
  for (let turn = 0; turn < OPENINGS; turn++) {
    const pressed = performance.now();
    pressNewTab();
    const input = await frameWhere(() => omniboxRows().length > 0 && omniboxInput());
    await framePainted();
    opened.push(performance.now() - pressed);
    await sleep(100);
    for (let length = 1; length <= TYPED.length; length++) {
      const key = performance.now();
      setInputValue(input, TYPED.slice(0, length));
      await framePainted();
      typed.push(performance.now() - key);
      await sleep(40);
    }
    dispatchKey(input, "Escape");
    await frameWhere(() => omniboxInput() === null);
    await sleep(150);
  }
  return { open: stats(opened), type: stats(typed) };
}

/** Pins pages whose titles change five times a second, and counts the frames while they do. */
async function watchingPins(url: string, interval: number) {
  const { space, tabs } = current();
  if (space === null) throw new Error("The window is on no space.");
  const before = tabs.length;
  for (let index = 0; index < PINNED; index++) await browser.open(`${url}/ticker/${index}`);
  const isTicker = ({ url }: { url: string }) => url.includes("/ticker/");
  await until((state) => state.tabs.length >= before + PINNED, 30_000);
  const tickers = current().tabs.filter(isTicker);
  await items.move(
    tickers.map(({ id }) => ({ tab: id })),
    { space, to: "pinned", folder: null, index: null }
  );
  await until((state) => state.links.length >= tickers.length);
  await sleep(500);
  const counted = await scene("pinned", () => countFrames(sleep(PINNED_MS), interval));
  for (const { pin } of current().links) await pins.delete(pin);
  await until((state) => !state.tabs.some(isTicker));
  return counted;
}

/** Closes tabs from the top of the list, each as the last has gone. */
async function closing(interval: number) {
  return countFrames(
    (async () => {
      for (let index = 0; index < CLOSED; index++) {
        const { id } = current().listed[0];
        await browser.close(id);
        await until((state) => !state.listed.some((tab) => tab.id === id));
      }
    })(),
    interval
  );
}
