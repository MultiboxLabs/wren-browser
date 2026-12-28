// What is left of a change to the canvas, from 1 to 0, as its pages go to where
// they now belong: the room of a page that leaves (closing.ts), or how far one
// has yet to go (moving.ts). The styles read it (layout.ts), and nothing is drawn
// again on the way.

import { animate, type MotionValue, type Transition } from "motion/react";
import { useLayoutEffect, useRef } from "react";

export type Running = { left: MotionValue<number> };

/** Runs each of `running` out once, from when it first comes, and tells `done` of each that has. */
export function useRunOut<T extends Running>(running: readonly T[], motion: Transition, done: (each: T) => void) {
  const started = useRef(new WeakSet<T>());
  useLayoutEffect(() => {
    for (const each of running) {
      if (started.current.has(each)) continue;
      started.current.add(each);
      void animate(each.left, 0, { ...motion, onComplete: () => done(each) });
    }
  }, [running]);
}
