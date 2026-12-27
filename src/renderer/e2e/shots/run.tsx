// Opens one of the website's screenshots (catalog.ts) in a real Dev Wren.app
// for scripts/shots.ts to capture: gives the window its size, makes the
// shot's spaces, pins and tabs by the calls the sidebar makes, and brings its
// page to the front. The app starts on an empty data folder for each shot,
// so there is nothing to clear, and the script ends it once it has captured.

import { useEffect } from "react";
import { addSpace } from "@/e2e/drag-steps";
import { closeOmnibox, hasHeard, heardOf, settled, shieldFromPointer, tabsOf, until } from "@/e2e/dragging";
import { shownOn } from "@/e2e/harness";
import { HearsSpaces } from "@/e2e/hears";
import { browser, type BrowserTab, items, pins, profiles, settings, spaces } from "@/ipc";
import { report, type ShotConfig } from "@/perf/run-data";
import { defaultTheme } from "@/utils/theme/theme";
import { type PinSeed, SHOTS, sitesOf, type SpaceSeed } from "./catalog";
import { bringForward, flat, inUse, place, startOnce, still, turn } from "./pages";
import { openState, prepareState } from "./states";

/** How long a real site may take to show itself. */
const LOAD_TIMEOUT_MS = 12_000;

/** Inside the BrowserProvider, whose tabs the run reads. */
export function ShotRun({ config }: { config: ShotConfig }) {
  useEffect(() => startOnce(() => open(config)), []);
  return <HearsSpaces />;
}

async function open(config: ShotConfig) {
  const shot = SHOTS.find((shot) => shot.name === config.shot);
  if (!shot) throw new Error(`There is no shot named ${config.shot}.`);
  shieldFromPointer();
  await place(config.size, config);
  // What a new user is shown once, which a shot is not about.
  await settings.update({ favoritesTipDismissed: true, defaultBrowserCardDismissed: true });
  const made = await makeSpaces(shot.spaces);
  const shown = made.find(({ seed }) => holds(seed, shot.front));
  if (!shown) throw new Error(`No space of ${shot.name} has ${shot.front}.`);
  for (const { id, seed } of made) await fill(id, seed);
  await bringForward(shown.id, shot.front);
  closeOmnibox();
  await settled();
  await still([shot.front]);
  const at = { space: shown.id, front: shot.front };
  if (shot.state) await prepareState(shot.state, at);
  await turn();
  if (shot.state) await openState(shot.state, at);
  // Its window comes in front of this one, and its page says when it is ready (settings.tsx).
  if (shot.state?.kind === "archiveSetting") return;
  await inUse();
  await report({ kind: "ready" });
}

type Made = { id: number; seed: SpaceSeed };

const holds = ({ favourites = [], pins = [], tabs = [] }: SpaceSeed, url: string) =>
  [...favourites, ...sitesOf(pins), ...tabs].some((site) => site.url === url);

/** Makes the shot's spaces in their order, the first of them from the one the app starts with. */
async function makeSpaces(seeds: SpaceSeed[]): Promise<Made[]> {
  const [start] = await spaces.list();
  const known = await profiles.list();
  const made: Made[] = [];
  for (const seed of seeds) {
    const look = {
      name: seed.name,
      icon: seed.icon,
      theme: { ...defaultTheme(seed.colour), appearance: "light" as const }
    };
    let profile = seed.profile ? known.find(({ name }) => name === seed.profile)?.id : start.profile;
    if (!profile) {
      const entry = await profiles.create(seed.profile!);
      known.push(entry);
      profile = entry.id;
    }
    const space = made.length === 0 ? await spaces.update(start.id, look) : await spaces.create(profile, look);
    addSpace(space.id);
    made.push({ id: space.id, seed });
  }
  return made;
}

/** Opens what `seed` holds in `space`. Each pin is opened once, as it has no title or icon of its page until then. */
async function fill(space: number, { favourites = [], pins: pinned = [], tabs = [] }: SpaceSeed) {
  if (favourites.length + pinned.length + tabs.length === 0) return;
  await shownOn(space);
  await until(
    () => hasHeard(space),
    () => `The page has no tabs of space ${space}.`
  );
  for (const { url } of favourites) await items.add(url, { space, to: "favorites", index: null });
  await addPins(space, null, pinned);
  const kept = await pins.list(space);
  for (const pin of [...kept.favorites, ...flat(kept.pinned)]) await opened(space, () => pins.open(pin.id));
  // From the last, as each comes in at the top.
  for (const { url } of tabs.toReversed()) await opened(space, () => browser.open(url));

  const named = new Map(sitesOf(pinned).flatMap(({ url, name }) => (name ? [[url, name] as const] : [])));
  for (const pin of flat(kept.pinned)) {
    const name = pin.kind === "tab" && named.get(pin.page.url);
    if (name) await pins.rename(pin.id, name);
  }
}

/**
 * Opens a page by `open` and waits for it, loading it once more if it stalls,
 * as one can while the ad blocker starts. One page at a time: several at
 * once had some never begin.
 */
async function opened(space: number, open: () => Promise<unknown>) {
  const before = heardOf(space)?.active;
  await open();
  const front = () => tabsOf(space).find((tab) => tab.id === heardOf(space)?.active && tab.id !== before);
  const come = (hasCome: (tab: BrowserTab) => boolean) =>
    until(
      () => {
        const tab = front();
        return tab && hasCome(tab);
      },
      () => {
        const tab = front();
        return tab
          ? `${tab.url} did not load: it is at ${tab.progress}%, titled "${tab.title}", with ${tab.favicon ? "an" : "no"} icon.`
          : "A page did not come to the front.";
      },
      LOAD_TIMEOUT_MS
    );
  await come(hasCome).catch(async () => {
    await browser.reload();
    // A slow site may hold back its icon, and `still` waits for the page in front.
    await come((tab) => tab.title !== "");
  });
}

/**
 * Whether a tab's page has what its row shows. Some sites go on loading
 * trackers for minutes, so its load event is not waited for: the script
 * waits for all of a page that is in the picture (`still`).
 */
const hasCome = (tab: BrowserTab) => tab.title !== "" && tab.favicon !== null;

async function addPins(space: number, folder: number | null, seeds: PinSeed[]) {
  for (const seed of seeds) {
    if ("folder" in seed) {
      const id = await pins.newFolder(space, folder, null);
      await pins.rename(id, seed.folder);
      await addPins(space, id, seed.items);
      await pins.setOpen(id, seed.open);
    } else await items.add(seed.url, { space, to: "pinned", folder, index: null });
  }
}
