// How the Library takes the sidebar's place, and gives it back. Opening:
// the rail slides in from past the window's edge, the window's buttons on it,
// pushing what is beside it and the page right. The sidebar's content fades
// out there, and the Library's list fades in as it slides out from behind the
// rail. Closing: the rail slides back out with the buttons, the list goes back
// behind it, and the content fades back in beside it. Both are placed from the
// rail's edge and keep their width, so they move as one with it, and neither
// shows over it nor stretches.
//
// Each step is a value from 0 to 1, on one timeline, and what moves is
// placed from them: the sidebar (with the rail) widening for the Library, its
// rail and list, the sidebar's content, and the window's buttons. A press
// plays them on their timeline (`steps`). A swipe past the first space
// (sidebar/spaces/space-swipe.ts) sets them by how far the fingers have pulled
// the Library in, and they glide on from there as the fingers lift.

import {
  animate,
  type AnimationPlaybackControlsWithThen,
  type MotionValue,
  useMotionValue,
  useMotionValueEvent,
  useReducedMotion
} from "motion/react";
import { useLayoutEffect, useRef, useState } from "react";
import { EASE_DRAWER, EASE_OUT, SWIPE_GLIDE } from "@/utils/motion";

/** The width of the Library's rail, by which the sidebar widens. */
export const LIBRARY_RAIL = 88;

/**
 * The width of the rail's panel, which reaches the window's edge over the
 * sidebar's left padding: how far it comes in, and pushes what is beside it.
 */
export const RAIL_PANEL = LIBRARY_RAIL + 8;

/** How far behind the rail the list starts as it comes, and ends as it goes. */
const LIST_SLIDE = 48;

/**
 * Where the window's buttons are on the rail, from their place in the
 * sidebar (13 points in from its edge): centred on the rail's panel, which
 * is as wide as the rail and the sidebar's left padding, and as far down as
 * the Library's search field beside them. AppKit lays them out 60 points
 * wide, close button to zoom button: 14 points each, 23 apart, as it spaces
 * them in the window's compact toolbar.
 */
const BUTTONS_ON_RAIL = { x: (RAIL_PANEL - 60) / 2 - 13, y: 7 };

// What comes or goes eases out: fast at first, as the press that moved it.
// The rail pushes the list and the page as a drawer does.
//
// When each step starts and how long it takes, in seconds, each way. The
// steps overlap, so the motion is one movement rather than a staircase of
// small ones; closing is quicker, as the response to a press back.
const steps = {
  opening: {
    sidebar: { delay: 0, duration: 0.14, ease: EASE_OUT },
    list: { delay: 0.03, duration: 0.26, ease: EASE_OUT },
    rail: { delay: 0.06, duration: 0.28, ease: EASE_DRAWER }
  },
  closing: {
    rail: { delay: 0, duration: 0.22, ease: EASE_DRAWER },
    list: { delay: 0, duration: 0.16, ease: EASE_OUT },
    sidebar: { delay: 0.06, duration: 0.24, ease: EASE_OUT }
  }
} as const;

// With reduced motion, nothing slides: the list and the sidebar's content
// only cross-fade, and the rail is in or out at once.
const fade = { duration: 0.15, ease: EASE_OUT } as const;

const clamp = (value: number) => Math.min(1, Math.max(0, value));

// How far the Library is pulled in once the sidebar's content has gone, and
// its list starts to come.
const CONTENT_GONE = 0.4;

/**
 * How far the sidebar's content and the list are shown with the Library
 * pulled in as far as `at`, as the rail is. Fingers can stop anywhere, so one
 * goes before the other comes, and they never show through each other. The
 * list comes quickly, so the room is not left empty for long.
 */
export const shownAt = (at: number) => ({
  sidebar: 1 - clamp(at / CONTENT_GONE),
  list: 1 - (1 - clamp((at - CONTENT_GONE) / (1 - CONTENT_GONE))) ** 2
});

/** The Library as a swipe moves it, from 0, closed, to 1, open. */
export type LibraryPull = {
  /** How far in it is now. */
  at: () => number;
  /** Fingers take it where it is, stopping what moves it. Whether it was moving. */
  hold: () => boolean;
  /** Fingers pull it to `at`. */
  pull: (at: number) => void;
  /** Fingers let go: it opens or closes, from `velocity` (of the whole way, a second). */
  release: (open: boolean, velocity: number) => void;
};

export type LibraryMotion = {
  /** Open, 1, or closed, 0, from the start of each way, and 0 while fingers hold it: the window's buttons follow it. */
  open: MotionValue<number>;
  /** How far the rail is in: the sidebar widens by it. */
  rail: MotionValue<number>;
  /** How far the list is shown. */
  list: MotionValue<number>;
  /** How far the sidebar's own content is shown. */
  sidebar: MotionValue<number>;
  /** The Library is laid out: from when it opens, or a swipe starts to pull it in, until its list has gone. */
  present: boolean;
  /** Reduced motion: nothing slides, and what comes or goes only fades. */
  still: boolean;
  /** What a swipe moves it by. */
  swipe: LibraryPull;
};

/** The motion of a Library that is `open` or not, which a swipe changes by `setOpen`. */
export function useLibraryMotion(open: boolean, setOpen: (open: boolean) => void): LibraryMotion {
  const opened = useMotionValue(open ? 1 : 0);
  const rail = useMotionValue(open ? 1 : 0);
  const list = useMotionValue(open ? 1 : 0);
  const sidebar = useMotionValue(open ? 0 : 1);
  const [present, setPresent] = useState(open);
  if (open && !present) setPresent(true);
  const still = useReducedMotion() ?? false;

  // How far fingers have pulled it in, or it has glided since they lifted.
  const pulled = useMotionValue(open ? 1 : 0);
  // Fingers hold it.
  const held = useRef(false);
  // The way it last went, open or closed: a swipe's glide is under way by
  // the time `open` says so, and is left to it.
  const headed = useRef(open);
  // Where the fingers took it, and how far the content and the list were then
  // from where a pull that far has them, if they caught it on its way.
  const caught = useRef({ at: 0, sidebar: 0, list: 0 });
  // Bumped as anything new moves it.
  const turn = useRef(0);
  const moved = [pulled, rail, list, sidebar];
  const stop = () => {
    turn.current++;
    for (const value of moved) value.stop();
  };
  // It is no longer laid out once `closing` is over, unless something else
  // moved it meanwhile.
  const leaveAfter = (closing: AnimationPlaybackControlsWithThen) => {
    const mine = turn.current;
    void closing.then(() => {
      if (turn.current === mine) setPresent(false);
    });
  };
  useMotionValueEvent(pulled, "change", (to) => {
    const at = clamp(to);
    const from = caught.current;
    const shown = shownAt(at);
    // What they were off by goes as it nears either end, so nothing jumps.
    const left = at < from.at ? at / from.at : from.at < 1 ? (1 - at) / (1 - from.at) : 0;
    rail.set(at);
    sidebar.set(clamp(shown.sidebar + from.sidebar * left));
    list.set(clamp(shown.list + from.list * left));
  });

  const hold = () => {
    const moving = moved.some((value) => value.isAnimating());
    stop();
    held.current = true;
    // The window's buttons go by where the rail is, either way.
    opened.jump(0);
    const at = rail.get();
    const shown = shownAt(at);
    caught.current = { at, sidebar: sidebar.get() - shown.sidebar, list: list.get() - shown.list };
    pulled.jump(at);
    return moving;
  };
  const swipe: LibraryPull = {
    at: () => rail.get(),
    hold,
    pull: (at) => {
      // Closed or opened some other way meanwhile, it is taken again.
      if (!held.current) hold();
      if (at > 0) setPresent(true);
      pulled.set(at);
    },
    release: (open, velocity) => {
      setOpen(open);
      // Not held, as with Reduced Motion, it goes as a press sends it.
      if (!held.current) return;
      held.current = false;
      headed.current = open;
      opened.jump(open ? 1 : 0);
      const glide = animate(pulled, open ? 1 : 0, { ...SWIPE_GLIDE, velocity });
      if (!open) leaveAfter(glide);
    }
  };

  useLayoutEffect(() => {
    if (headed.current === open) return;
    headed.current = open;
    held.current = false;
    stop();
    opened.jump(open ? 1 : 0);
    const timing = open ? steps.opening : steps.closing;
    const to = (value: MotionValue<number>, target: number, step: keyof typeof timing) =>
      animate(value, target, still ? fade : timing[step]);
    to(sidebar, open ? 0 : 1, "sidebar");
    if (still) rail.jump(open ? 1 : 0);
    else to(rail, open ? 1 : 0, "rail");
    const listed = to(list, open ? 1 : 0, "list");
    if (!open) leaveAfter(listed);
  }, [open]);

  return { open: opened, rail, list, sidebar, present, still, swipe };
}

/** What the rail, and what is beside it, are placed by. */
type Placed = Pick<LibraryMotion, "rail" | "still">;

/** Where the rail is, from its place: off past the window's edge until it is in. */
export const railShift = ({ rail }: Placed) => -RAIL_PANEL * (1 - rail.get());

// How much of the list is still behind the rail. It goes by the rail, not by
// its own fade, so the two move as one.
const listBehind = ({ rail, still }: Placed) => (still ? 0 : LIST_SLIDE * (1 - rail.get()));

/** Where the list is, from its place past the rail: beside the rail, but for what is behind it. */
export const listShift = (motion: Placed) => railShift(motion) - listBehind(motion);

/** The list's `clip-path`, which cuts off what is behind the rail, and nothing at its other sides. */
export const listClip = (motion: Placed) => {
  const behind = listBehind(motion);
  return behind > 0 ? `inset(-100vh -100vw -100vh ${behind}px)` : "none";
};

/**
 * Where the sidebar's content is, from its place: as far right as the rail
 * pushes it, so it keeps the margin from the rail's edge that it has from the
 * window's.
 */
export const sidebarShift = ({ rail, still }: Placed) => (still ? 0 : RAIL_PANEL * rail.get());

/**
 * Where the window's buttons are, from their place in the sidebar, whose
 * left edge is at `left`. They are on the rail as the Library opens, coming
 * in with it from past the window's edge; and as it closes, until the rail
 * has taken them past the edge (`hiddenPast`), when they are back on the
 * sidebar's content, coming back with it.
 */
export function windowButtonsShift(motion: LibraryMotion, left: number, hiddenPast: number) {
  const rail = motion.rail.get();
  const onRail = { x: railShift(motion) + BUTTONS_ON_RAIL.x * rail, y: BUTTONS_ON_RAIL.y * rail };
  const opening = motion.open.get() === 1;
  if (opening || (rail > 0 && left + onRail.x > hiddenPast)) return onRail;
  return { x: sidebarShift(motion), y: 0 };
}
