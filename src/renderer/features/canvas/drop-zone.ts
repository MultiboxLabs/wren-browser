// The strip, as a page held on the canvas (lift.ts) finds it: carried over that, its
// tab may go to any row. One window has one strip, which says so while it is there.

export type DropZone = {
  /** The page of `tab` is held over it, or not, at `x` and `y` in the window. */
  follow: (tab: number, x: number, y: number) => boolean;
  /** It is held over it no more. */
  leave: () => void;
  /** It is let go of there: the move, or null if it changes nothing. */
  drop: (tab: number, y: number) => Promise<unknown> | null;
};

let zone: DropZone | null = null;

export const dropZone = () => zone;

/** Makes `next` the zone, until what it answers is called. */
export function offerDropZone(next: DropZone) {
  zone = next;
  return () => {
    if (zone === next) zone = null;
  };
}
