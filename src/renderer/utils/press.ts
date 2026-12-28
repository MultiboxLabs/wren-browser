// What a control does as it is pressed. `press` is the scale it takes: down on
// mouse-down, and back with a spring on mouse-up (or when the pointer leaves it
// pressed). Spread onto a motion element: <motion.button {...press(0.95)}>.
// `pressHandlers` is for one that acts on mouse-down, as a tab does.

import type { Transition } from "motion/react";
import type { MouseEvent, PointerEvent } from "react";

const spring: Transition = { type: "spring", stiffness: 700, damping: 40, mass: 0.6 };

/** `scale` suits the control's size: the larger it is, the less it should shrink. */
export function press(scale: number) {
  return { "data-press": "", whileTap: { scale }, transition: spring };
}

/**
 * The handlers of a tab pressed, wherever it is drawn: `onPress` as the
 * primary button goes down, `onMiddlePress` as the middle one does, which is
 * kept from starting an autoscroll.
 */
export function pressHandlers(onPress?: (event: PointerEvent) => void, onMiddlePress?: () => void) {
  return {
    onPointerDown: (event: PointerEvent) => {
      if (event.button === 0) onPress?.(event);
      else if (event.button === 1 && onMiddlePress) {
        event.preventDefault();
        onMiddlePress();
      }
    },
    onMouseDown: (event: MouseEvent) => {
      if (event.button === 1 && onMiddlePress) event.preventDefault();
    }
  };
}
