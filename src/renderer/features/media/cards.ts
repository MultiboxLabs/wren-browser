// Which of the window's tabs have a card in the sidebar's media player
// (features/media/player.tsx), from what each plays (`TabMedia`) and which
// are on screen. A card comes as media plays in a tab out of sight, and stays
// while it is paused, so it can be played again; it goes once the tab is on
// screen or closed, once its Stop button has ended its media, or a moment after
// the media ends by itself. Media paused before its tab was left has none, or
// every tab with a video half watched would leave one.

import { useEffect, useLayoutEffect, useState } from "react";
import { media as calls, type MediaAction, type TabMedia } from "@/ipc";
import { type BrowserShape, useTabShape, useWindowTabIds } from "@/stores/browser";
import { type HeardMedia, useHeardMedia } from "@/stores/media";
import { logFailureThen } from "@/utils/log";

/**
 * How long a tab is kept before its card shows, in milliseconds. A video goes
 * in Picture in Picture a moment after its tab is left (src/main/features/tabs/auto_pip.rs),
 * and its card would show until then.
 */
export const COME_AFTER = 200;

/**
 * How long a card stays once its tab has no media, in milliseconds. A page has
 * none for a moment between two tracks, and its card would go and come back. One
 * stopped from its card doesn't wait.
 */
export const GO_AFTER = 1500;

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
  /** Its media as last heard. */
  media: T;
  since: number;
  /** Since when it has had none, its card still showing; null while it has. */
  gone: number | null;
  /** Stop was pressed on its card, which goes as soon as its media does. */
  stopped: boolean;
};

/** Plays, or has its video in Picture in Picture. */
const isActive = ({ playing, pictureInPicture }: Played) => playing || pictureInPicture;

/** Its media is gone, and was stopped from its card or has been gone too long for the card to stay. */
const expired = ({ gone, stopped }: Kept, now: number) => gone !== null && (stopped || now - gone >= GO_AFTER);

/** It has a card. */
const shows = (kept: Kept, now: number) =>
  !kept.media.pictureInPicture && now - kept.since >= COME_AFTER && !expired(kept, now);

/**
 * The tabs kept, the one that last started to play at the end, from those kept
 * before and the media `heard` now, by which tabs are `seen` and which `open`. A
 * video in Picture in Picture is kept as if it played: as that window closes,
 * which may pause it, its card comes. A card that shows stays for `GO_AFTER`
 * once its media is gone, unless it was stopped, while its tab is open and out
 * of sight.
 */
export function nextKept<T extends Played>(
  was: readonly Kept<T>[],
  heard: readonly T[],
  { seen, open }: { seen: ReadonlySet<number>; open: ReadonlySet<number> },
  now: number
): Kept<T>[] {
  const stayed: Kept<T>[] = [];
  const started: Kept<T>[] = [];
  const unseen = new Map(heard.filter(({ tab }) => !seen.has(tab)).map((media) => [media.tab, media]));
  for (const kept of was) {
    if (expired(kept, now)) continue;
    const { tab } = kept.media;
    const media = unseen.get(tab);
    unseen.delete(tab);
    if (!media) {
      if (shows(kept, now) && open.has(tab) && !seen.has(tab)) stayed.push({ ...kept, gone: kept.gone ?? now });
    } else if (isActive(media) && !isActive(kept.media)) {
      // Played again, it is no longer stopped.
      started.push({ ...kept, media, gone: null, stopped: false });
    } else {
      stayed.push({ ...kept, media, gone: null });
    }
  }
  for (const media of unseen.values()) {
    if (isActive(media)) started.push({ media, since: now, gone: null, stopped: false });
  }
  return [...stayed, ...started];
}

/** The tabs `kept`, with `tab` marked as stopped from its card or not. */
export function withStopped<T extends Played>(kept: readonly Kept<T>[], tab: number, stopped: boolean): Kept<T>[] {
  return kept.map((each) => (each.media.tab === tab ? { ...each, stopped } : each));
}

/** The media with a card, of the tabs `kept`, in their order. */
export function cardsOf<T extends Played>(kept: readonly Kept<T>[], now: number): T[] {
  return kept.filter((each) => shows(each, now)).map(({ media }) => media);
}

/** How long until time alone brings or takes the next card, in milliseconds; null if it will do neither. */
export function nextDue(kept: readonly Kept[], now: number): number | null {
  const due = kept
    .flatMap(({ since, gone }) => [since + COME_AFTER, ...(gone === null ? [] : [gone + GO_AFTER])])
    .filter((at) => at > now);
  return due.length === 0 ? null : Math.min(...due) - now;
}

/**
 * The media with a card in the window's sidebar, the one that last started to
 * play at the end, and what asks a tab's media for an action from its card.
 */
export function useMediaCards() {
  const heard = useHeardMedia();
  // By its fields: the shape is a new object at each draw until the tabs are said.
  const { active, selected, splits } = useTabShape();
  const ids = useWindowTabIds();
  const [kept, setKept] = useState<Kept<HeardMedia>[]>([]);
  const [now, setNow] = useState(0);
  useLayoutEffect(() => {
    const now = performance.now();
    const tabs = { seen: onScreen({ active, selected, splits }), open: new Set(ids) };
    setNow(now);
    setKept((was) => nextKept(was, heard, tabs, now));
  }, [heard, active, selected, splits, ids]);
  useEffect(() => {
    const wait = nextDue(kept, now);
    if (wait === null) return;
    const timer = setTimeout(() => setNow(performance.now()), wait + 1);
    return () => clearTimeout(timer);
  }, [kept, now]);

  const control = (tab: number, action: MediaAction) => {
    const markStopped = (stopped: boolean) => {
      if (action === "stop") setKept((was) => withStopped(was, tab, stopped));
    };
    // Marked first: its media may be gone before the call is answered.
    markStopped(true);
    calls.control(tab, action).catch(logFailureThen(() => markStopped(false)));
  };
  return { cards: cardsOf(kept, now), control };
}
