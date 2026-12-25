// Which of the window's tabs have a card in the sidebar's media player
// (components/media/player.tsx), from what each plays (ipc/media.ts) and which
// are on screen. A card comes as media plays in a tab out of sight, and stays
// while it is paused, so it can be played again; it goes once the tab is on
// screen or its media stops. Media paused before its tab was left has none, or
// every tab with a video half watched would leave one.

import { useEffect, useLayoutEffect, useState, useSyncExternalStore } from "react";
import { follow, hasApp, media, type TabMedia } from "@/ipc";
import { type BrowserShape, useTabShape } from "./browser";

/** What a tab plays, and when the page heard so, by `performance.now()`: where its position moves on from. */
export type HeardMedia = TabMedia & { heardAt: number };

/** A tab out of sight whose media has played there, since when, and whether it was playing as last heard. */
export type Kept = { tab: number; since: number; active: boolean };

/**
 * How long a tab is kept before its card shows, in milliseconds. A video goes
 * in Picture in Picture a moment after its tab is left (main/tabs/auto_pip.rs),
 * and its card would show until then.
 */
export const COME_AFTER = 200;

let heard: HeardMedia[] = [];
const listeners = new Set<() => void>();
const subscribe = (listener: () => void) => {
  listeners.add(listener);
  return () => void listeners.delete(listener);
};

if (hasApp) {
  follow(media.state, media.onState, (list) => {
    const heardAt = performance.now();
    heard = list.map((each) => ({ ...each, heardAt }));
    listeners.forEach((listener) => listener());
  });
}

/** The tabs on screen: the active one or, while that is a peek, the tab behind it too; and the other of either's split. */
export function onScreen({ active, selected, splits }: Pick<BrowserShape, "active" | "selected" | "splits">) {
  const tabs = new Set([active, selected].filter((tab) => tab !== null));
  for (const { first, second } of splits) {
    if (tabs.has(first)) tabs.add(second);
    else if (tabs.has(second)) tabs.add(first);
  }
  return tabs;
}

/**
 * The tabs kept, the one that last started to play at the end, from those kept
 * before and what plays now. A video in Picture in Picture is kept as if it
 * played: as that window closes, which may pause it, its card comes.
 */
export function nextKept(
  was: readonly Kept[],
  playing: readonly Pick<TabMedia, "tab" | "playing" | "pictureInPicture">[],
  seen: ReadonlySet<number>,
  now: number
): Kept[] {
  const stayed: Kept[] = [];
  const started: Kept[] = [];
  const media = new Map(playing.filter(({ tab }) => !seen.has(tab)).map((each) => [each.tab, each]));
  for (const kept of was) {
    const each = media.get(kept.tab);
    if (!each) continue;
    media.delete(kept.tab);
    const active = each.playing || each.pictureInPicture;
    (active && !kept.active ? started : stayed).push({ ...kept, active });
  }
  for (const each of media.values()) {
    if (each.playing || each.pictureInPicture) started.push({ tab: each.tab, since: now, active: true });
  }
  return [...stayed, ...started];
}

/** The media with a card, of the tabs `kept`, in their order. */
export function cardsOf<T extends Pick<TabMedia, "tab" | "pictureInPicture">>(
  kept: readonly Kept[],
  media: readonly T[],
  now: number
): T[] {
  return kept.flatMap(({ tab, since }) => {
    const each = media.find((each) => each.tab === tab);
    return each && !each.pictureInPicture && now - since >= COME_AFTER ? [each] : [];
  });
}

/** Where the media is at `now`, in milliseconds from its start; null if that isn't known. */
export function positionAt({ position, heardAt }: Pick<HeardMedia, "position" | "heardAt">, now: number) {
  if (!position) return null;
  const at = position.at + position.rate * (now - heardAt);
  return Math.max(0, Math.min(at, position.duration));
}

/** The media with a card in the window's sidebar, the one that last started to play at the end. */
export function useMediaCards(): HeardMedia[] {
  const list = useSyncExternalStore(subscribe, () => heard);
  // By its fields: the shape is a new object at each draw until the tabs are said.
  const { active, selected, splits } = useTabShape();
  const [kept, setKept] = useState<Kept[]>([]);
  const [now, setNow] = useState(0);
  useLayoutEffect(() => {
    const now = performance.now();
    setNow(now);
    setKept((was) => nextKept(was, list, onScreen({ active, selected, splits }), now));
  }, [list, active, selected, splits]);
  // Looks again as the next one has been kept long enough.
  useEffect(() => {
    const waits = kept.map(({ since }) => since + COME_AFTER - now).filter((wait) => wait > 0);
    if (waits.length === 0) return;
    const timer = setTimeout(() => setNow(performance.now()), Math.min(...waits) + 1);
    return () => clearTimeout(timer);
  }, [kept, now]);
  return cardsOf(kept, list, now);
}
