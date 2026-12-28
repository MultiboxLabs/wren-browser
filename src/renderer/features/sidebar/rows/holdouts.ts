// What a container of a list (the space's pinned section, a folder) still
// shows of its rows while it is folded, its holdout (folding.tsx draws it):
// the row of the active tab as it folds, or of the tab that becomes active in
// it while it is folded. The holdout stays, active or not, until its tab
// closes, another row's tab takes its place, or the rows unfold again.

import { useEffect, useRef, useState } from "react";
import { FOLD } from "./row-motion";

/**
 * What a container shows folded: its row's key, and whether the container
 * is opening, its rows unfolding under the holdout still.
 */
export type Holdout = { key: string; opening: boolean };

/**
 * What a container shows next, from what it showed (`was`): while `folded`,
 * the row of the `active` tab if it `has` it, or else the one it showed if
 * it still has that; as it opens, the one it showed, until its rows have
 * unfolded (`useHoldouts`).
 */
export function nextHoldout(
  was: Holdout | undefined,
  folded: boolean,
  active: string | undefined,
  has: (key: string) => boolean
): Holdout | undefined {
  const key = folded && active !== undefined && has(active) ? active : was?.key;
  return (folded || was) && key !== undefined && has(key) ? { key, opening: !folded } : undefined;
}

const sameHoldouts = <C>(a: ReadonlyMap<C, Holdout>, b: ReadonlyMap<C, Holdout>) =>
  a.size === b.size &&
  [...a].every(
    ([container, { key, opening }]) => b.get(container)?.key === key && b.get(container)?.opening === opening
  );

/**
 * What each of a list's containers shows, by `C`, kept from one drawing to
 * the next: `next` works it out from what each showed (`nextHoldout`). Once
 * the opening ones' rows have unfolded, they show nothing.
 */
export function useHoldouts<C>(
  next: (was: (container: C) => Holdout | undefined) => ReadonlyMap<C, Holdout>
): ReadonlyMap<C, Holdout> {
  const [kept, setKept] = useState<ReadonlyMap<C, Holdout>>(new Map());
  const holdouts = next((container) => kept.get(container));
  // Kept as it is drawn, as React allows for a component's own state.
  if (!sameHoldouts(holdouts, kept)) setKept(holdouts);

  // Each container waits for its own rows, as one can open while another
  // still is.
  const waits = useRef(new Map<C, ReturnType<typeof setTimeout>>());
  useEffect(() => {
    const waiting = waits.current;
    waiting.forEach((wait, container) => {
      if (holdouts.get(container)?.opening) return;
      clearTimeout(wait);
      waiting.delete(container);
    });
    holdouts.forEach(({ opening }, container) => {
      if (!opening || waiting.has(container)) return;
      const unfolded = () => {
        waiting.delete(container);
        setKept((kept) => new Map([...kept].filter(([other]) => other !== container)));
      };
      waiting.set(container, setTimeout(unfolded, FOLD.duration * 1000));
    });
  }, [holdouts]);
  useEffect(() => {
    const waiting = waits.current;
    return () => {
      waiting.forEach(clearTimeout);
      waiting.clear();
    };
  }, []);

  return holdouts;
}
