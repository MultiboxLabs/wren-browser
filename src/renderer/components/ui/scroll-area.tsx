// A list that scrolls with a scrollbar of its own over its right edge, as
// the platform's overlay scrollbars are: a thin thumb that shows as the
// list scrolls, fades a moment after it stops, and can be dragged. Unlike
// Chromium's, it can start below a bar the list scrolls under, so it
// measures only the part of the list that can be read, and end above a
// rounded corner (`scrollbarTop`, `scrollbarBottom`). The list
// rubber-bands at its ends (`data-bounces`, index.css). The thumb is
// `--scroll-thumb`, which the page sets.

import { ScrollArea as Radix } from "radix-ui";
import type { ReactNode, Ref } from "react";
import { cn } from "@/utils/cn";

export function ScrollArea({
  className,
  viewportClassName,
  viewportRef,
  scrollbarTop = "0px",
  scrollbarBottom = "0px",
  children
}: {
  /** The box it fills, which the scrollbar is placed in. */
  className?: string;
  /** The element that scrolls. */
  viewportClassName?: string;
  viewportRef?: Ref<HTMLDivElement>;
  /** How far from the top the scrollbar starts, and from the bottom it ends, as CSS lengths. */
  scrollbarTop?: string;
  scrollbarBottom?: string;
  children: ReactNode;
}) {
  return (
    <Radix.Root type="scroll" className={cn("relative", className)}>
      <Radix.Viewport ref={viewportRef} data-bounces="" disableImplicitContentElement className={viewportClassName}>
        {/* Radix measures this to size the thumb. As a table, its default,
            it would grow to fit text that should truncate. */}
        <Radix.Content style={{ display: "block" }}>{children}</Radix.Content>
      </Radix.Viewport>
      {/* Shown at once as the list scrolls, it fades out when Radix hides it,
          and takes no clicks while hidden. */}
      <Radix.Scrollbar
        forceMount
        orientation="vertical"
        style={{ top: scrollbarTop, bottom: scrollbarBottom }}
        className="z-1 flex w-3 touch-none p-0.75 select-none data-[state=hidden]:pointer-events-none data-[state=hidden]:opacity-0 data-[state=hidden]:transition-opacity data-[state=hidden]:duration-move data-[state=hidden]:ease-out"
      >
        <Radix.Thumb className="flex-1 rounded-full bg-(--scroll-thumb)" />
      </Radix.Scrollbar>
    </Radix.Root>
  );
}
