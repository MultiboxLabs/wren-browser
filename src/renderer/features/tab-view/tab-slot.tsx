// A tab's slot in the box the pages are in (tab-view.tsx): the card its page is
// in, with the address bar atop it and what is drawn over it. Where it goes and
// how it looks there is its placement (placement.ts).

import { memo, type RefObject, useLayoutEffect, useRef, useState } from "react";
import { PageAddressBar } from "@/features/address/page-bar";
import { Button } from "@/components/ui/button/button";
import { browser, type BrowserTab, type SplitSide } from "@/ipc";
import { useTab } from "@/stores/browser";
import { useWindowMargins } from "@/features/window/margins";
import { useBarColour, useFollowTopColour } from "@/features/address/top-colour";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { logFailure } from "@/utils/log";
import { useClosePicture } from "./close-picture";
import { FindBar } from "./find-bar";
import { useHeldPage } from "./held-page";
import { LinkStatus } from "./link-status";
import { LoadingBar } from "./loading-bar";
import { LoadingLine } from "./loading-line";
import type { Grip, Placement } from "./placement";
import { BEHIND_PEEK, CARD, PEEK_EDGE, PEEK_PAGE, PEEK_UNDER, SLOT } from "./slot-dom";
import type { Surface } from "./slots";
import { keptPage, useDropFrame } from "./split-drop-frame";

// One tab's persistent slot. Keeps the exact same wrapper hierarchy around
// <wren-view> whether visible or hidden so React never unmounts the element,
// and mounts no tab subscriptions or chrome while hidden.
export const TabSlot = memo(function TabSlot({
  id,
  hidden,
  place,
  inFront,
  behindPeek,
  slotRef,
  active,
  surface,
  bar,
  underButtons,
  join,
  ahead,
  half,
  onOpenCommandBar,
  onPictured,
  onHeld,
  gripOf
}: {
  id: number;
  hidden: boolean;
  /** Where it goes, hidden or not. */
  place: Placement;
  /** A peek's, in front of the tab behind it. */
  inFront: boolean;
  /** The tab of the peek it is behind, which darkens it (peek/peek.css), hidden or not. */
  behindPeek?: number;
  /** The slot's element: a peek's, which its cover moves. */
  slotRef?: RefObject<HTMLDivElement | null>;
  /** The active tab's, which the find bar is on. */
  active: boolean;
  surface: Surface;
  /** The address bar sits atop the page (reserves its height while hidden too). */
  bar: boolean;
  /** The window's buttons are over the bar's end. */
  underButtons: boolean;
  /** The card's edges that are square, where they meet another card (`joinOf`). */
  join?: string;
  /** It is drawn ahead, still out of sight (card.css). */
  ahead: boolean;
  /** The half it takes in the split a dragged tab would make with it (split-drop.tsx). */
  half?: SplitSide;
  /** With it, the page has its address bar atop it, whose address opens this. */
  onOpenCommandBar?: () => void;
  /** With it, once its tab has closed it shows its page's last frame, if there is one, and says so. */
  onPictured?: (tab: number) => void;
  /** Its page has drawn at the size its placement holds it at. */
  onHeld?: (tab: number) => void;
  /** With it, its bar has a grip its tab is dragged by. */
  gripOf?: (tab: number) => Grip;
}) {
  const ownSlot = useRef<HTMLDivElement>(null);
  const slot = slotRef ?? ownSlot;
  // Followed here, as the slot outlasts its bar, which goes while the tab is hidden.
  useFollowTopColour(id, bar && !hidden);
  // Its page keeps its size as its frame slides into its half and back,
  // clipped there, so it is not laid out again.
  const keepsSize = useDropFrame(slot, half, place.beside === true);
  // Its page's last frame as its tab closes, drawn in the page's place while the
  // slot leaves.
  const [lastFrame, setLastFrame] = useState<ImageBitmap | null>(null);
  useClosePicture(
    slot,
    (picture) => {
      setLastFrame(picture);
      onPictured?.(id);
    },
    onPictured !== undefined
  );
  useHeldPage(slot, place.held, () => onHeld?.(id));
  const frameClass = hidden ? "" : surface === "fullScreen" ? "bg-black" : surface === "bare" ? "bg-card" : CARD;
  return (
    <div
      ref={slot}
      style={place.style}
      {...{ [BEHIND_PEEK]: behindPeek }}
      data-out-of-sight={ahead ? "" : undefined}
      className={cn(
        SLOT,
        "absolute flex min-h-0 min-w-0",
        !place.style && "inset-0",
        inFront && "z-2",
        hidden && "pointer-events-none invisible"
      )}
    >
      {/* With no margins, there is no gap above the card for it, and a
          line along the top of the page shows the loading instead, as it
          does on a Mini Wren's page. A peek's card stands over the page
          behind, with no gap of its own, and always has the line. */}
      {!hidden && surface === "card" && !inFront && <TabLoadingBar id={id} />}
      <div
        // Square where it meets another card only without margins (card.css).
        // A peek's card stands over the others, and meets none.
        data-join={inFront ? undefined : join}
        // No fill of its own under its page's corners (card.css).
        data-page={surface === "card" ? "" : undefined}
        // A peek's card, which stands over the tabs behind (peek/peek.css).
        data-peek={inFront ? "" : undefined}
        className={cn(frameClass, "no-drag relative flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden")}
      >
        {bar &&
          (hidden ? (
            <div className="h-page-bar shrink-0" />
          ) : (
            onOpenCommandBar && (
              <TabAddressBar
                id={id}
                active={active}
                closable={place.closable}
                gripOf={gripOf}
                underButtons={underButtons}
                onOpenCommandBar={onOpenCommandBar}
              />
            )
          ))}
        {/* The page, with the card's corners below the bar, and all four without one. */}
        <div
          // A peek's, which keeps its size as its frame grows round it (peek/motion.ts).
          {...{ [PEEK_PAGE]: inFront ? "" : undefined }}
          style={keepsSize ? keptPage(bar) : undefined}
          className={cn("relative min-h-0 flex-1", bar ? "rounded-b-[inherit]" : "rounded-[inherit]")}
        >
          {/* Its colour until it draws (card.css), a peek's its own (peek/peek.css). */}
          <div className={cn("page-under", inFront && PEEK_UNDER)} />
          <wren-view
            data-id={`tab-${id}`}
            hidden={hidden}
            onFocus={
              place.activates && !hidden && !active ? () => void browser.activate(id).catch(logFailure) : undefined
            }
            // Cut off by the card as that takes a new size.
            style={place.held?.page}
            className="absolute inset-0 block rounded-[inherit]"
          />
          {lastFrame && <LastFrame picture={lastFrame} />}
          {!hidden && <TabOverlays id={id} surface={surface} line={inFront} />}
          {!hidden && active && <FindBar tab={id} />}
        </div>
        {/* A peek's edge, over its page and its bar (peek/peek.css). */}
        {inFront && <div className={PEEK_EDGE} />}
      </div>
      {/* Over the card's shadow, which would dim it. */}
      {place.beside && !hidden && <div className="card-glow" data-active={active ? "" : undefined} />}
    </div>
  );
});

// Drawn once, and then let go of, as it holds GPU memory until it is.
function LastFrame({ picture }: { picture: ImageBitmap }) {
  const canvas = useRef<HTMLCanvasElement>(null);
  // Read before it is let go of, which leaves it none: a canvas given another
  // size is cleared.
  const [{ width, height }] = useState(() => ({ width: picture.width, height: picture.height }));
  const drawn = useRef(false);
  useLayoutEffect(() => {
    if (drawn.current) return;
    drawn.current = true;
    canvas.current?.getContext("2d")?.drawImage(picture, 0, 0);
    picture.close();
  }, []);
  return (
    <canvas
      ref={canvas}
      aria-hidden
      width={width}
      height={height}
      className="absolute inset-0 size-full rounded-[inherit]"
    />
  );
}

function TabLoadingBar({ id }: { id: number }) {
  const margins = useWindowMargins();
  const tab = useTab(id);
  return margins && tab ? <LoadingBar loading={tab.loading} /> : null;
}

function TabAddressBar({
  id,
  active,
  closable = false,
  gripOf,
  underButtons,
  onOpenCommandBar
}: {
  id: number;
  active: boolean;
  closable?: boolean;
  gripOf?: (tab: number) => Grip;
  underButtons: boolean;
  onOpenCommandBar: () => void;
}) {
  const tab = useTab(id);
  const topColour = useBarColour(id);
  return tab ? (
    <PageAddressBar
      tab={tab}
      active={active}
      closable={closable}
      // A pin's tab stays where it is.
      grip={tab.role === "pin" ? undefined : gripOf?.(id)}
      topColour={topColour}
      underButtons={underButtons}
      onOpenCommandBar={onOpenCommandBar}
    />
  ) : (
    <div className="h-page-bar shrink-0" />
  );
}

// `line` shows the loading as a line along the page's top whatever the
// margins, as a peek's does.
function TabOverlays({ id, surface, line }: { id: number; surface: Surface; line: boolean }) {
  const margins = useWindowMargins();
  const tab = useTab(id);
  if (!tab) return null;
  return (
    <>
      {tab.crashed ? <Crashed tab={tab} /> : <LinkStatus tab={id} />}
      {surface !== "fullScreen" && (line || surface === "bare" || !margins) && (
        <LoadingLine loading={tab.loading} progress={tab.progress} />
      )}
    </>
  );
}

// Over a tab whose page's process has died, which shows nothing. It takes the
// page's corners itself, as the page and its other layers do: left to the
// card's clip, its corners came and went until the window was resized.
function Crashed({ tab }: { tab: BrowserTab }) {
  return (
    <div className="absolute inset-0 grid place-items-center rounded-[inherit] bg-card">
      <div className="flex flex-col items-center gap-3 text-fg-2">
        <p className="font-semibold">{strings.miniWren.crash.stopped}</p>
        <Button
          variant="filled"
          // Reload acts on the active tab, which the other side of a split
          // may not be.
          onClick={() => browser.activate(tab.id).then(() => browser.reload())}
          className="font-semibold"
        >
          {strings.miniWren.crash.reload}
        </Button>
      </div>
    </div>
  );
}
