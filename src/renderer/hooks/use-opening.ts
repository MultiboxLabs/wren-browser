import { useRef, useState } from "react";

/**
 * What a dialog or a popover is up for, `null` before the first. It stays set
 * as it closes, for its exit, and each opening has a `key` of its own, so what
 * was typed or tried the last time is not left in it.
 */
export function useOpening<T>() {
  const [opening, setOpening] = useState<{ value: T; open: boolean; key: number } | null>(null);
  const openings = useRef(0);
  return {
    opening,
    show: (value: T) => setOpening({ value, open: true, key: ++openings.current }),
    close: () => setOpening((opening) => opening && { ...opening, open: false })
  };
}
