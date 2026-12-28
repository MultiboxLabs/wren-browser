// Where the space's list is cut off, at its top and its bottom edges. A
// hairline is drawn at each while any of the list goes on past it, so it can
// be seen to scroll on: at the top by the list itself (tab-list.tsx); at the
// bottom by the sidebar (sidebar.tsx), and higher, as the update's card
// or the media player covers the bottom of the list as it opens.

import { motion, type MotionValue, useMotionValue, useMotionValueEvent, useTransform } from "motion/react";
import { createContext, type RefObject, useContext, useEffect, useState } from "react";
import { cn } from "@/utils/cn";

/** How far the list goes on below its bottom edge, in points: none, or less than none, if it ends above it. */
export const ListBelowContext = createContext<MotionValue<number> | null>(null);

/**
 * Keeps `ListBelowContext` to how far `content` goes on below the bottom of
 * `scroller`, which scrolls it, up to where `room` begins: the room after the
 * last row is not the list's, as it holds nothing to scroll to. Says whether
 * any of it is scrolled away above its top.
 */
export function useListEdges(
  scroller: RefObject<HTMLElement | null>,
  content: RefObject<HTMLElement | null>,
  room: RefObject<HTMLElement | null>
) {
  const below = useContext(ListBelowContext);
  const [above, setAbove] = useState(false);
  useEffect(() => {
    const element = scroller.current;
    const list = content.current;
    const empty = room.current;
    if (!element || !list || !empty) return;
    const measure = () => {
      setAbove(element.scrollTop > 1);
      below?.set(empty.offsetTop - element.scrollTop - element.clientHeight);
    };
    element.addEventListener("scroll", measure, { passive: true });
    // At first, once the frame is laid out: now, it would lay the page out
    // an extra time, as a glide to another space starts. Then as rows come and
    // go, and as the sidebar is resized: a row that comes moves the room, and
    // resizes the list, or the room, if it fills the rest.
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    observer.observe(list);
    observer.observe(empty);
    return () => {
      element.removeEventListener("scroll", measure);
      observer.disconnect();
      below?.set(0);
    };
  }, [below]);
  return { above };
}

/**
 * What covers the bottom of the list, and where it is cut off then: the
 * downloads' shelf, which fades it by its own `shelfMask`, and the cards at
 * the sidebar's bottom as they open. The media player is right under the
 * content, and the update's card is under the player, whose room it covers
 * first.
 */
export function useListCover(shelfMask: MotionValue<string>) {
  /** How far each card reaches up over the content, and how much room the player takes, which each card keeps. */
  const update = useMotionValue(0);
  const media = useMotionValue(0);
  const mediaRoom = useMotionValue(0);
  const cover = useTransform(() => Math.max(0, media.get(), update.get() - mediaRoom.get()));
  /** For the content, which is cut off at the cards and fades under the shelf. */
  const mask = useTransform(() => {
    const height = cover.get();
    const layers = [
      shelfMask.get(),
      height > 0 ? `linear-gradient(black calc(100% - ${height}px), transparent 0)` : "none"
    ];
    return layers.filter((layer) => layer !== "none").join(", ") || "none";
  });
  /** For `ListBelowContext`. */
  const below = useMotionValue(0);
  /** Where the list is cut off, from the content's bottom: at its bottom edge, or where a card reaches. */
  const edge = useTransform(cover, (height) => -height);
  /** Whether any of the list goes on below there. */
  const [cutOff, setCutOff] = useState(false);
  useMotionValueEvent(
    useTransform(() => below.get() + cover.get() > 1),
    "change",
    setCutOff
  );
  return { update, media, mediaRoom, mask, below, edge, cutOff };
}

/**
 * The hairline where the list is cut off, `shown` while any of it goes on
 * past there. Edge to edge: past the content's padding on the left, and on
 * the right, the floating sidebar's padding or, docked, the gap to the page,
 * as wide; but inside the floating sidebar's 1px edge (`.floating-panel`),
 * which it would otherwise cross. `y` moves it from the top of what holds it.
 */
export function ListHairline({ shown, y, className }: { shown: boolean; y?: MotionValue<number>; className?: string }) {
  return (
    <motion.div
      style={{ y }}
      className={cn(
        "pointer-events-none absolute -inset-x-[7px] top-0 h-px bg-(--list-edge) transition-opacity duration-fade",
        shown ? "opacity-100" : "opacity-0",
        className
      )}
    />
  );
}
