// When the media player's pile (player.tsx) fans out and folds again: as the
// pointer rests on it and leaves, or as the keyboard's focus comes and goes.

import { type FocusEvent, useEffect, useLayoutEffect, useRef, useState } from "react";
import { heldOrder } from "./pile";

// How long the pointer rests on it before it opens, and how long after it
// leaves that it closes, in milliseconds: enough that passing over it on the
// way to the buttons below, or slipping off it, does nothing.
const OPEN_AFTER = 60;
const CLOSE_AFTER = 100;

export type Fan = {
  open: boolean;
  /**
   * It has as many cards as it last opened or closed with, so what moves is the
   * fan. One that comes or goes since moves them otherwise (motion.ts).
   */
  fanning: boolean;
  /** The keyboard's focus opened it, which is shown at once. */
  byKey: boolean;
};

/** The fan of `tabs`' cards, their order, the front one last, and the handlers of the box round them. */
export function useFan(tabs: readonly number[]) {
  // The order as it opened, kept while it is open; null while it is closed.
  const [held, setHeld] = useState<readonly number[] | null>(null);
  const [fanned, setFanned] = useState<number | null>(null);
  const [byKey, setByKey] = useState(false);
  const open = held !== null;
  useLayoutEffect(() => setFanned(null), [tabs.length]);
  // Only opening and closing by the keyboard is at once, not what comes after.
  useEffect(() => {
    if (!open) setByKey(false);
  }, [open]);

  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
  useEffect(() => () => clearTimeout(timer.current), []);
  const after = (wait: number, open: boolean) => {
    clearTimeout(timer.current);
    timer.current = setTimeout(() => {
      setHeld((held) => (open ? (held ?? tabs) : null));
      setFanned(tabs.length);
    }, wait);
  };

  const fan: Fan = { open, fanning: fanned === tabs.length, byKey };
  return {
    fan,
    order: heldOrder(held, tabs),
    handlers: {
      onPointerEnter: () => {
        setByKey(false);
        after(OPEN_AFTER, true);
      },
      onPointerLeave: () => after(CLOSE_AFTER, false),
      onFocus: ({ target }: FocusEvent<HTMLElement>) => {
        if (open || !target.matches(":focus-visible")) return;
        setByKey(true);
        after(0, true);
      },
      onBlur: ({ currentTarget, relatedTarget }: FocusEvent<HTMLElement>) => {
        if (!currentTarget.contains(relatedTarget) && !currentTarget.matches(":hover")) after(0, false);
      }
    }
  };
}
