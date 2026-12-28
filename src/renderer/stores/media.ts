// Which of the window's tabs have a card in the sidebar's media player
// (features/media/player.tsx), from what each plays (`TabMedia`) and which
// are on screen. A card comes as media plays in a tab out of sight, and stays
// while it is paused, so it can be played again; it goes once the tab is on
// screen or closed, or a moment after its media stops. Media paused before its
// tab was left has none, or every tab with a video half watched would leave one.

import { useEffect, useLayoutEffect, useState } from "react";
import { media, type TabMedia } from "@/ipc";
import { appValue, useKept } from "./app-value";
import { type BrowserShape, useTabShape, useWindowTabIds } from "./browser";

/** What a tab plays, and when the page heard so, by `performance.now()`: where its position moves on from. */
export type HeardMedia = TabMedia & { heardAt: number };

/**
 * How long a tab is kept before its card shows, in milliseconds. A video goes
 * in Picture in Picture a moment after its tab is left (main/tabs/auto_pip.rs),
 * and its card would show until then.
 */
export const COME_AFTER = 200;

/**
 * How long a card stays once its tab has no media, in milliseconds. A page has
 * none for a moment between two tracks, and its card would go and come back.
 */
export const GO_AFTER = 1000;

const heardNow = (list: TabMedia[]): HeardMedia[] => {
  const heardAt = performance.now();
  return list.map((each) => ({ ...each, heardAt }));
};

const heard = appValue<HeardMedia[]>({
  ask: () => media.state().then(heardNow),
  listen: (listener) => media.onState((list) => listener(heardNow(list))),
  initial: []
});
// From the start, not from when the player first shows, so a card knows when
// its media was heard.
heard.start();

/** The tabs on screen: the active one or, while that is a peek, the tab behind it too; and the other of either's split. */
export function onScreen({ active, selected, splits }: Pick<BrowserShape, "active" | "selected" | "splits">) {
  const tabs = new Set([active, selected].filter((tab) => tab !== null));
  for (const { first, second } of splits) {
    if (tabs.has(first)) tabs.add(second);
    else if (tabs.has(second)) tabs.add(first);
  }
  return tabs;
}

/** What a card goes by of what its tab plays. */
type Played = Pick<TabMedia, "tab" | "playing" | "pictureInPicture">;

/** A tab out of sight whose media has played there. */
export type Kept<T extends Played = Played> = {
  tab: number;
  since: number;
  /** Its media as last heard. */
  media: T;
  /** Since when it has had none, its card still showing; null while it has. */
  gone: number | null;
};

/** Plays, or has its video in Picture in Picture. */
const isActive = ({ playing, pictureInPicture }: Played) => playing || pictureInPicture;

/** Its media has been gone too long for its card to stay. */
const expired = ({ gone }: Kept, now: number) => gone !== null && now - gone >= GO_AFTER;

/**
 * The tabs kept, the one that last started to play at the end, from those kept
 * before and what plays now. A video in Picture in Picture is kept as if it
 * played: as that window closes, which may pause it, its card comes. A card
 * that shows stays for `GO_AFTER` once its media is gone, while its tab is open
 * and out of sight.
 */
export function nextKept<T extends Played>(
  was: readonly Kept<T>[],
  playing: readonly T[],
  seen: ReadonlySet<number>,
  open: ReadonlySet<number>,
  now: number
): Kept<T>[] {
  const stayed: Kept<T>[] = [];
  const started: Kept<T>[] = [];
  const media = new Map(playing.filter(({ tab }) => !seen.has(tab)).map((each) => [each.tab, each]));
  for (const kept of was) {
    if (expired(kept, now)) continue;
    const each = media.get(kept.tab);
    if (!each) {
      const shows = now - kept.since >= COME_AFTER && !kept.media.pictureInPicture;
      if (shows && open.has(kept.tab) && !seen.has(kept.tab)) stayed.push({ ...kept, gone: kept.gone ?? now });
      continue;
    }
    media.delete(kept.tab);
    (isActive(each) && !isActive(kept.media) ? started : stayed).push({ ...kept, media: each, gone: null });
  }
  for (const each of media.values()) {
    if (isActive(each)) started.push({ tab: each.tab, since: now, media: each, gone: null });
  }
  return [...stayed, ...started];
}

/** The media with a card, of the tabs `kept`, in their order. */
export function cardsOf<T extends Played>(kept: readonly Kept<T>[], now: number): T[] {
  return kept.flatMap((each) =>
    !each.media.pictureInPicture && now - each.since >= COME_AFTER && !expired(each, now) ? [each.media] : []
  );
}

/** Where the media is at `now`, in milliseconds from its start; null if that isn't known. */
export function positionAt({ position, heardAt }: Pick<HeardMedia, "position" | "heardAt">, now: number) {
  if (!position) return null;
  const at = position.at + position.rate * (now - heardAt);
  return Math.max(0, Math.min(at, position.duration));
}

/** The media with a card in the window's sidebar, the one that last started to play at the end. */
export function useMediaCards(): HeardMedia[] {
  const list = useKept(heard);
  // By its fields: the shape is a new object at each draw until the tabs are said.
  const { active, selected, splits } = useTabShape();
  const ids = useWindowTabIds();
  const [kept, setKept] = useState<Kept<HeardMedia>[]>([]);
  const [now, setNow] = useState(0);
  useLayoutEffect(() => {
    const now = performance.now();
    setNow(now);
    setKept((was) => nextKept(was, list, onScreen({ active, selected, splits }), new Set(ids), now));
  }, [list, active, selected, splits, ids]);
  // Looks again as the next card is due to come or go.
  useEffect(() => {
    const due = kept.flatMap(({ since, gone }) => [since + COME_AFTER, ...(gone === null ? [] : [gone + GO_AFTER])]);
    const waits = due.map((at) => at - now).filter((wait) => wait > 0);
    if (waits.length === 0) return;
    const timer = setTimeout(() => setNow(performance.now()), Math.min(...waits) + 1);
    return () => clearTimeout(timer);
  }, [kept, now]);
  return cardsOf(kept, now);
}
