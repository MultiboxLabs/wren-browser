import type { SplitsRatio, SplitsSplit } from "./types.generated";

/** Two tabs shown side by side, or one above the other, as one. */
export type TabSplit = SplitsSplit;

export const splits = {
  /** The first tab's share, as the divider is dragged and once it is let go. */
  setRatio: (id: string, ratio: number, dragging: boolean) =>
    wren.invoke<null>("splits.setRatio", { id, ratio, dragging } satisfies SplitsRatio)
};
