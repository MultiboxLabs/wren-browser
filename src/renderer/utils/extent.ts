// How wide or tall an element is, as it changes.

import { type RefObject, useLayoutEffect, useState } from "react";

/**
 * The width of `box`, or its height if `stacked`; 0 until it is measured, and
 * while `stacked` is undefined, as nothing needs it. Call it in the component
 * that draws the box: a child's layout effect runs as the box first mounts,
 * before React sets its ref.
 */
export function useExtent(box: RefObject<HTMLElement | null>, stacked: boolean | undefined) {
  const [extent, setExtent] = useState(0);
  useLayoutEffect(() => {
    const element = box.current;
    if (!element || stacked === undefined) return;
    const measure = () => setExtent(stacked ? element.clientHeight : element.clientWidth);
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    return () => observer.disconnect();
  }, [box, stacked]);
  return extent;
}
