// How the media player's cards, and the room they take, move (player.tsx): the
// fan quickly, as the pointer waits for it, and all else a little softer.

import type { Transition } from "motion/react";
import { EASE_DRAWER, EASE_LEAVE, EASE_OUT } from "@/utils/motion";
import type { Fan } from "./fan";
import { placeInPile } from "./pile";

/** The pile fanning out under the pointer, and folding again once it has left. */
const FAN: Transition = { duration: 0.2, ease: EASE_OUT };

/**
 * All else that moves does so together, as one thing: a card coming, those it
 * joins stepping back, the list making room, a gap closing.
 */
const MOVE: Transition = { duration: 0.26, ease: EASE_DRAWER };

/** A card is solid well before it is in place, so what is behind it never shows through for long. */
const FADE_IN: Transition = { duration: 0.14, ease: EASE_OUT };

/** A card that goes is out of the way of those that take its place. */
export const LEAVE: Transition = {
  duration: 0.18,
  ease: EASE_DRAWER,
  opacity: { duration: 0.14, ease: EASE_LEAVE },
  zIndex: { duration: 0 }
};

/** The last card's room closes as it goes, a little after, as a row's in the list. */
const ROOM_CLOSES: Transition = { duration: 0.22, delay: 0.03, ease: EASE_DRAWER };

/** With the pile open, the list comes back over a card's place once the card has mostly faded. */
const COVER_CLOSES: Transition = { ...MOVE, delay: 0.06 };

const AT_ONCE: Transition = { duration: 0 };

// How far below its place a card comes from and goes to, in points, and how
// much smaller it is there.
const BELOW = 16;
const AWAY = 0.95;

/** What the player goes by as it moves: its fan, whether it is staying, and Reduce Motion, with which things only fade. */
export type Moment = Fan & { present: boolean; still: boolean };

/** It opens and closes at once, with no motion. */
export const isInstant = ({ byKey, still }: Moment) => still || byKey;

/**
 * How each of the player's boxes moves at this moment: the `room` it takes under
 * the list, its `reach` up over the list, and a `card`.
 */
export function transitionsOf(moment: Moment) {
  const { open, fanning, byKey, present, still } = moment;
  if (!present) {
    const closes = still ? AT_ONCE : ROOM_CLOSES;
    return { room: closes, reach: closes, card: LEAVE };
  }
  const instant = isInstant(moment);
  const move = instant ? AT_ONCE : fanning ? FAN : MOVE;
  const fade = byKey ? AT_ONCE : fanning ? FAN : FADE_IN;
  const gapCloses = open && !fanning && !instant;
  return {
    room: still ? AT_ONCE : MOVE,
    reach: gapCloses ? COVER_CLOSES : move,
    card: { ...move, opacity: fade }
  };
}

/** Where a card `depth` cards behind the front one comes from: a little below its place. */
export function comesFrom(depth: number, { open, still }: Moment) {
  const place = placeInPile(depth, open);
  if (still) return { ...place, opacity: 0 };
  return { ...place, y: place.y + BELOW, scale: place.scale * AWAY, opacity: 0 };
}

/**
 * Where it goes: the front one the way it came. One behind another has nowhere
 * to go, and only shrinks away.
 */
export function goesTo(depth: number, moment: Moment) {
  return depth === 0 ? comesFrom(depth, moment) : { ...comesFrom(depth, moment), y: placeInPile(depth, moment.open).y };
}
