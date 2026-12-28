import { useLayoutEffect, useRef, useState } from "react";

/**
 * `callback` as a function that is the same each time, and calls the one last
 * drawn: for a handler given to many, who would all draw again as it changed.
 * Not for while something draws, when it may be the last one still.
 */
export function useStableCallback<Args extends unknown[], Result>(callback: (...args: Args) => Result) {
  const latest = useRef(callback);
  useLayoutEffect(() => {
    latest.current = callback;
  });
  const [stable] = useState(
    () =>
      (...args: Args): Result =>
        latest.current(...args)
  );
  return stable;
}
