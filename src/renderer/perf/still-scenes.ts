// The scenes of the performance run (run.tsx) that need the window's tabs to
// keep still, so that what they cost is not lost among the busy tabs'
// changes: the window left alone, gliding between two spaces, the sidebar
// hidden and kept, and floating out and away, dragging a split's divider,
// a page loading in front, and wren://migrate in front, whose sky drifts.
// Each is timed by the frames the page draws, and run as a scene of the run
// (marks.ts).

import { browser, items, perf, spaces as spacesOfApp } from "@/ipc";
import { strings } from "@/strings";
import type { StillResults } from "./budgets";
import { countFrames, framePainted, frameWhere, sleep } from "./frames";
import { scene } from "./marks";
import { current, until } from "./watched";

// How many tabs keep still in the window's list as the scenes run.
const STILL_TABS = 50;
// How many times the window glides to the other space and back, the
// sidebar is hidden and kept, and floats out and away.
const GLIDES = 6;
const DOCKS = 4;
const FLOATS = 6;
// Longer than the sidebar takes to slide (sidebar/motion.ts).
const SLID_MS = 400;
// How long the divider is dragged, and how long the page in front loads.
const DRAG_MS = 2000;
const LOADING_SECONDS = 4;
// The page that brings things over from another browser, whose sky drifts
// as long as it shows.
const MIGRATE = "wren://migrate";

/** Runs the still scenes, on a display that draws a frame every `interval` ms, with the tabs of the run's pages at `url`. */
export async function stillScenes(url: string, interval: number): Promise<StillResults> {
  // Left alone, once what the window does as it opens is done.
  await sleep(3000);
  await scene("idle", () => sleep(10_000));
  const idle = { animations: running() };

  const before = current().tabs.length;
  for (let index = 0; index < STILL_TABS; index++) await browser.open(`${url}/still/${index}`);
  const { tabs } = await until((state) => state.tabs.length >= before + STILL_TABS, 30_000);
  const opened = tabs.filter((tab) => tab.url.includes("/still/"));
  await until((state) => state.tabs.every((tab) => !tab.loading), 30_000);
  await sleep(500);

  const glide = await gliding("glide", interval);
  const { dock, float } = await sliding(interval);
  const divider = await draggingDivider(opened[0].id, opened[1].id, interval);
  const loading = await loadingInFront(url, interval);
  await migrateInFront();

  for (const tab of current().tabs) {
    if (["/still/", "/slow/", MIGRATE].some((part) => tab.url.includes(part))) await browser.close(tab.id);
  }
  await until((state) => state.tabs.length <= before, 30_000);
  return { idle, glide, dock, float, divider, loading };
}

/** Glides to a second space of another colour and back, as its button is pressed, counting the frames, as the scene `name`. */
export async function gliding(name: string, interval: number) {
  const space = current().space;
  const all = await spacesOfApp.list();
  const own = all.find(({ id }) => id === space);
  if (!own) throw new Error("The window's space is not among the spaces.");
  const hue = (own.theme.primary.hue + 180) % 360;
  const other = await spacesOfApp.create(own.profile, {
    name: "Other",
    icon: own.icon,
    theme: { ...own.theme, primary: { ...own.theme.primary, hue } }
  });
  const button = (id: number) => document.querySelector<HTMLElement>(`[data-space-slot="${id}"] button`);
  await frameWhere(() => button(other.id) !== null);
  await sleep(500);

  const counted = await scene(name, () =>
    countFrames(
      (async () => {
        for (let step = 0; step < GLIDES * 2; step++) {
          const to = step % 2 === 0 ? other.id : own.id;
          button(to)!.click();
          await frameWhere(
            () => current().space === to && !document.documentElement.hasAttribute("data-space-sliding")
          );
          await sleep(150);
        }
      })(),
      interval
    )
  );
  await spacesOfApp.delete(other.id);
  return counted;
}

/**
 * Hides the docked sidebar and keeps it again by its button, then, hidden,
 * brings it out floating and sends it away as the pointer would, counting
 * the frames of each.
 */
async function sliding(interval: number) {
  // By its label's start, as the key after it is the user's to change.
  const label = (open: boolean) => (open ? strings.sidebar.buttons.hide : strings.sidebar.buttons.keep);
  const button = (open: boolean) => document.querySelector<HTMLElement>(`button[aria-label^="${label(open)}"]`);
  if (!button(true)) throw new Error("The sidebar is not docked.");

  const dock = await scene("dock", () =>
    countFrames(
      (async () => {
        for (let step = 0; step < DOCKS; step++) {
          button(true)!.click();
          await sleep(SLID_MS);
          // Hidden, it is kept from where it floats.
          await perf.hover(true);
          await sleep(SLID_MS);
          (await frameWhere(() => button(false))).click();
          await perf.hover(false);
          await sleep(SLID_MS);
        }
      })(),
      interval
    )
  );

  button(true)!.click();
  await sleep(SLID_MS);
  const float = await scene("float", () =>
    countFrames(
      (async () => {
        for (let step = 0; step < FLOATS; step++) {
          await perf.hover(true);
          await sleep(SLID_MS);
          await perf.hover(false);
          await sleep(SLID_MS);
        }
      })(),
      interval
    )
  );
  await perf.hover(true);
  await sleep(SLID_MS);
  (await frameWhere(() => button(false))).click();
  await perf.hover(false);
  await frameWhere(() => button(true));
  return { dock, float };
}

/**
 * Splits the two tabs, shows them, and drags their divider to and fro by
 * the pointer, as a person does, counting the frames and what the app sent
 * the page of its tabs meanwhile.
 */
async function draggingDivider(first: number, second: number, interval: number) {
  const space = current().space;
  if (space === null) throw new Error("The window is on no space.");
  await items.move([{ tab: second }], { space, to: "split", with: { tab: first }, side: "right" });
  await browser.activate(first);
  await until((state) => state.current?.id === first && state.splits.some((split) => split.first === first));
  const divider = await frameWhere(() =>
    [...document.querySelectorAll<HTMLElement>('[role="separator"]')].find(
      (separator) => separator.parentElement?.querySelector(":scope > canvas") !== null
    )
  );
  await sleep(500);

  const box = divider.getBoundingClientRect();
  const from = { x: box.left + box.width / 2, y: box.top + box.height / 2 };
  const pointer = (x: number) => ({
    bubbles: true,
    cancelable: true,
    pointerId: 1,
    pointerType: "mouse",
    button: 0,
    buttons: 1,
    clientX: x,
    clientY: from.y
  });
  await perf.counts();
  const counted = await scene("divider", async () => {
    divider.dispatchEvent(new PointerEvent("pointerdown", pointer(from.x)));
    const start = performance.now();
    let x = from.x;
    const frames = await countFrames(sleep(DRAG_MS), interval, (now) => {
      x = from.x + 120 * Math.sin(((now - start) / DRAG_MS) * 2 * Math.PI);
      divider.dispatchEvent(new PointerEvent("pointermove", pointer(x)));
    });
    divider.dispatchEvent(new PointerEvent("pointerup", { ...pointer(x), buttons: 0 }));
    await framePainted();
    return frames;
  });
  const counts = await perf.counts();
  return { ...counted, messages: counts.bytes.length, kilobytes: counts.bytes.reduce((a, b) => a + b, 0) / 1024 };
}

/** Opens a page that loads for a few seconds, in front, and counts the frames while it does. */
async function loadingInFront(url: string, interval: number) {
  await browser.open(`${url}/slow/${LOADING_SECONDS + 2}`);
  await until((state) => state.current?.url.includes("/slow/") === true && state.current.loading);
  return scene("loading", () => countFrames(sleep(LOADING_SECONDS * 1000), interval));
}

/**
 * Opens wren://migrate in front and leaves it a few seconds, for the script
 * to read what its sky costs. The script counts its renderer among the
 * tabs'.
 */
async function migrateInFront() {
  await browser.open(MIGRATE);
  await until((state) => state.current?.url.startsWith(MIGRATE) === true && !state.current.loading);
  await sleep(1500);
  await scene("migrate", () => sleep(5000));
}

/** The page's animations that are running, each by its name and what it moves. */
function running() {
  return document
    .getAnimations()
    .filter((animation) => animation.playState === "running")
    .map((animation) => {
      const name = animation instanceof CSSAnimation ? animation.animationName : animation.id || "animation";
      const target = (animation.effect as KeyframeEffect | null)?.target;
      return `${name} on ${target ? `${target.tagName.toLowerCase()}.${[...target.classList].join(".")}` : "nothing"}`;
    });
}
