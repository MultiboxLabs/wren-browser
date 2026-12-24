// A split's two pages: side by side or one above the other, with a divider
// between them that the user drags. Every split of the window's spaces has its
// placements (placement.ts), so hidden ones keep their halves too.

import { type CSSProperties, type RefObject, useLayoutEffect, useMemo, useState } from "react";
import { ResizeHandle } from "@/components/ui/resize-handle";
import { type SplitSide, splits as splitsOfApp, type TabSplit } from "@/ipc";
import type { Edge, Placement } from "./placement";

// The divider's thickness, as the gap beside the side panel.
const DIVIDER = 10;
// The least either side of a split shrinks to.
const SIDE_MIN = 160;

// Whole-pixel placement for a side of a split.
const extent = (ratio: number) => `round(nearest, calc((100% - ${DIVIDER}px) * ${ratio}), 1px)`;

// The edge at which a half on each side meets the other half.
const MEETS: Record<SplitSide, readonly Edge[]> = {
  left: ["right"],
  right: ["left"],
  top: ["bottom"],
  bottom: ["top"]
};

// An even split's half as insets from the box's sides, the same box as
// `splitPlaces`', which a frame slides between (split-drop-frame.ts).
function half(side: SplitSide): Placement {
  const first = extent(0.5);
  const stacked = side === "top" || side === "bottom";
  const [start, end] = stacked ? (["top", "bottom"] as const) : (["left", "right"] as const);
  const across = stacked ? { left: 0, right: 0 } : { top: 0, bottom: 0 };
  const along =
    side === start
      ? { [start]: 0, [end]: `calc(100% - ${first})` }
      : { [start]: `calc(${first} + ${DIVIDER}px)`, [end]: 0 };
  return { style: { ...across, ...along }, meets: MEETS[side] };
}

/** The halves of the split a dragged tab would make (split-drop.tsx). */
export const HALVES: Record<SplitSide, Placement> = {
  left: half("left"),
  right: half("right"),
  top: half("top"),
  bottom: half("bottom")
};

/** The half that is left of a split whose other half is on this side. */
export const OPPOSITE: Record<SplitSide, SplitSide> = { left: "right", right: "left", top: "bottom", bottom: "top" };

/** The placements of a split's two tabs, the first with `ratio` of the room. */
export function splitPlaces({ first, second, stacked }: TabSplit, ratio: number): [number, Placement][] {
  const size = extent(ratio);
  const rest = `calc(100% - ${DIVIDER}px - ${size})`;
  const across = stacked ? { left: 0, right: 0 } : { top: 0, bottom: 0 };
  const placed = (side: SplitSide, style: CSSProperties): Placement => ({
    style: { ...across, ...style },
    meets: MEETS[side],
    beside: true,
    closable: true
  });
  return stacked
    ? [
        [first, placed("top", { top: 0, height: size })],
        [second, placed("bottom", { bottom: 0, height: rest })]
      ]
    : [
        [first, placed("left", { left: 0, width: size })],
        [second, placed("right", { right: 0, width: rest })]
      ];
}

/**
 * The placements of the tabs of `splits`, and the divider of `shown`, the one
 * whose divider is out, if any, in `box`.
 */
export function useSplits(
  splits: readonly TabSplit[],
  shown: TabSplit | undefined,
  box: RefObject<HTMLElement | null>
) {
  // The user's drag of the shown split's divider, ahead of Chromium's word on it.
  // Once it ends, `from` is the split's ratio as the app had it then: the
  // drag's steps are not sent back (src/main/tabs/divider.rs), so the drag's
  // ratio stays until the app's word on the split differs from it.
  const [drag, setDrag] = useState<{ split: string; ratio: number; from?: number } | null>(null);
  const dragged = splits.find(
    ({ id, ratio }) => id === drag?.split && (drag.from === undefined || ratio === drag.from)
  );
  const ratio = dragged && drag?.ratio;
  const room = useBoxExtent(box, shown?.stacked);

  const kept = useMemo(() => new Map(splits.flatMap((split) => splitPlaces(split, split.ratio))), [splits]);
  const places = useMemo(
    () => (dragged && ratio !== undefined ? new Map([...kept, ...splitPlaces(dragged, ratio)]) : kept),
    [kept, dragged, ratio]
  );

  const divider = shown && (
    <SplitDivider
      boxExtent={room}
      split={shown}
      ratio={dragged?.id === shown.id && ratio !== undefined ? ratio : shown.ratio}
      onDrag={(ratio) => setDrag({ split: shown.id, ratio })}
      onEnd={() => {
        if (dragged?.id !== shown.id || ratio === undefined) return setDrag(null);
        splitsOfApp.setRatio(shown.id, ratio, false);
        setDrag({ split: shown.id, ratio, from: shown.ratio });
      }}
    />
  );
  return { places, divider };
}

// The width of `box`, or its height if `stacked`, as it changes, while a
// split's divider is shown (`stacked` is set); 0 otherwise. Measured here, as
// the box's own component: a child's layout effect runs as the box first
// mounts, before React sets its ref.
function useBoxExtent(box: RefObject<HTMLElement | null>, stacked: boolean | undefined) {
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

function SplitDivider({
  boxExtent,
  split,
  ratio,
  onDrag,
  onEnd
}: {
  /** The box's width, or its height if `split` is stacked. */
  boxExtent: number;
  split: TabSplit;
  ratio: number;
  onDrag: (ratio: number) => void;
  onEnd: () => void;
}) {
  const room = Math.max(0, boxExtent - DIVIDER);
  const offset = extent(ratio);
  const style: CSSProperties = split.stacked
    ? { left: 0, right: 0, top: offset, height: DIVIDER }
    : { top: 0, bottom: 0, left: offset, width: DIVIDER };

  return (
    <ResizeHandle
      width={Math.round(room * ratio)}
      range={{ min: SIDE_MIN, max: Math.max(SIDE_MIN, room - SIDE_MIN) }}
      edge={split.stacked ? "bottom" : "right"}
      grip
      className="absolute"
      style={style}
      onResize={(pixels) => {
        if (!room) return;
        const next = pixels / room;
        onDrag(next);
        splitsOfApp.setRatio(split.id, next, true);
      }}
      onEnd={onEnd}
    />
  );
}
