// The window's tabs: every open tab of the window keeps its <wren-view>
// element, and tabs not shown are hidden with `hidden`, so switching tabs or
// spaces shows a page as it last drew instead of detaching and re-attaching
// it. A split's two tabs sit side by side or one above the other, with a
// divider between them, and keep their halves while hidden. A page in full
// screen has the window to itself, without its card. A Mini Wren's page has
// no card either (`bare`): it is edge to edge, under the window's toolbar.
// A peek is drawn in front of the tab behind it, which is laid out as if it
// were active and darkened, as a card inset in its box, with its buttons
// beside it (peek/peek.tsx). A hidden peek keeps its card's size, and the
// tabs behind it stay darkened, so a peek switched back to shows as it was.
// A peek that has just closed stays until the picture of its last frame
// comes, which it goes back by (peek/closing.ts).
// In a window laid out as a stack, the pages are on a canvas, in rows one above
// another, a row's tabs side by side, a split's two as any others. It slides
// and scrolls to the active one (canvas/canvas.ts).
// A tab dragged from the sidebar to an edge of the page shows the split a
// drop would make (split-drop.tsx): the page takes the other half, at its
// own size, clipped, and the dragged tab's half is drawn beside it.

import { type CSSProperties, memo, type RefObject, useEffect, useLayoutEffect, useRef, useState } from "react";
import { motion } from "motion/react";
import { PageAddressBar } from "@/components/address/page-bar";
import type { Canvas } from "@/components/canvas/canvas";
import { type Column, columnStyle, heldPage } from "@/components/canvas/layout";
import { useHeldPage } from "@/components/canvas/resizing";
import { CanvasScrollbar } from "@/components/canvas/scrollbar";
import { useClosePicture, useClosingPeek } from "@/components/peek/closing";
import { PEEK_FRAME, PeekCover } from "@/components/peek/peek";
import { Button } from "@/components/ui/button";
import { ResizeHandle } from "@/components/ui/resize-handle";
import { appWindow, browser, type BrowserTab, hasApp, type Peek, type SplitSide, splits, type TabSplit } from "@/ipc";
import { useAddressBar, useMatchPageColour } from "@/state/address-bar";
import { useTab, useWindowPeeks, useWindowSplits, useWindowTabIds } from "@/state/browser";
import { useWindowMargins } from "@/state/margins";
import { useTopColour } from "@/state/top-colour";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { logFailure } from "@/utils/log";
import { FindBar } from "./find-bar";
import { LinkStatus } from "./link-status";
import { LoadingBar } from "./loading-bar";
import { LoadingLine } from "./loading-line";
import { DropHalf, type HalfOf, SplitDrop, useSplitPreview } from "./split-drop";
import { keptPage, useDropFrame } from "./split-drop-frame";

/** An edge of a card that meets another card, whose corners are square (card.css). */
type Edge = "left" | "right" | "top" | "bottom";
/** A side of a split: the first, left or top, or the second. */
type Half = "first" | "second";
/** A tab's place in its split. */
type SplitPlace = { split: TabSplit; side: Half };
/** How a visible slot frames its page. */
type Surface = "card" | "fullScreen" | "bare";

// The divider's thickness, as the gap beside the side panel.
const DIVIDER = 10;
// The least either side of a split shrinks to.
const SIDE_MIN = 160;

export function TabView({
  active,
  split,
  peek,
  canvas = null,
  fullScreen = false,
  bare = false,
  besidePanel = false,
  omniboxOpen = false,
  onOpenCommandBar
}: {
  /** The active tab's ID, or the tab in full screen; null while the space has none. */
  active: number | null;
  /** The split of the tab laid out, the active one or the tab behind its peek, if it is in one. */
  split?: TabSplit;
  /** The active tab's peek, if it is one: the tab behind it is laid out, and it goes in front. */
  peek?: Peek;
  /** Where the pages go in a window laid out as a stack; none in any other. */
  canvas?: Canvas | null;
  fullScreen?: boolean;
  /** Edge to edge, with no card round it, and the line along its top to show its loading: a Mini Wren's. */
  bare?: boolean;
  /** The side panel is at the page's right, which its cards meet. */
  besidePanel?: boolean;
  /** The omnibox is open over the window, so switching tabs does not take the keyboard from it. */
  omniboxOpen?: boolean;
  /** What a click on the address atop a page opens; with none, no page has an address bar atop it. */
  onOpenCommandBar?: () => void;
}) {
  const windowTabIds = useWindowTabIds();
  const windowSplits = useWindowSplits();
  const windowPeeks = useWindowPeeks();
  const setting = useAddressBar();
  const matchPageColour = useMatchPageColour();
  const margins = useWindowMargins();
  const box = useRef<HTMLDivElement>(null);
  // The user's drag of the shown split's divider, ahead of Chromium's word on it.
  // Once it ends, `from` is the split's ratio as the app had it then: the
  // drag's steps are not sent back (src/main/tabs/divider.rs), so the drag's
  // ratio stays until the app's word on the split differs from it.
  const [drag, setDrag] = useState<{ split: string; ratio: number; from?: number } | null>(null);
  const dragged =
    drag && (drag.from === undefined || windowSplits.find((each) => each.id === drag.split)?.ratio === drag.from)
      ? drag
      : null;
  // The peek's card, which its cover moves, and the canvas it is drawn in
  // on its way, kept here so it draws the peek going after it has closed.
  const peekCard = useRef<HTMLDivElement>(null);
  const peekCanvas = useRef<HTMLCanvasElement>(null);
  // The row of the canvas that shows, whose split tabs are columns as the rest are.
  const row = fullScreen ? null : (canvas?.row ?? null);
  const shownSplit = !fullScreen && !bare && !row ? split : undefined;
  const closing = useClosingPeek(!fullScreen && !bare ? peek : undefined, windowTabIds, windowPeeks);
  const { peek: shownPeek, tabIds } = closing;
  // The split a tab dragged over the page would make with it.
  const splitPreview = useSplitPreview(shownSplit !== undefined);
  const { preview } = splitPreview;
  // The tab laid out as the window's: the active one, or the one behind its peek.
  const laidOut = shownPeek?.behind ?? active;
  const shownRatio = shownSplit && dragged?.split === shownSplit.id ? dragged.ratio : shownSplit?.ratio;
  const boxExtent = useBoxExtent(box, shownSplit && !shownPeek ? shownSplit.stacked : undefined);
  // The edges of the whole box that meet another card, as a lone tab's
  // card's would: the peek's card, opening out to fill it, takes its look.
  const boxJoin = !margins ? joinEdges(undefined, false, besidePanel) : undefined;
  // The dropped tab's half of a split, with the corners that meet the other
  // square without margins.
  const halfOf: HalfOf = (side) => {
    const { half, stacked } = droppedHalf(side);
    return { style: halfInsets(half, stacked), join: !margins ? joinEdges(half, stacked, besidePanel) : undefined };
  };

  useFocusActiveTab(active, !bare && !omniboxOpen);

  // Every tab in a split across the window's spaces, so hidden splits keep
  // their halves too.
  const splitByTab = new Map<number, SplitPlace>();
  for (const each of windowSplits) {
    splitByTab.set(each.first, { split: each, side: "first" });
    splitByTab.set(each.second, { split: each, side: "second" });
  }
  // Every peek across the window's spaces, the hidden ones too, and the one
  // that has just closed.
  const { peekTabs, peekBehind } = peekPlaces(bare ? [] : closing.peeks, splitByTab);
  // Those that have closed too, while their pages leave the canvas, in the same
  // order as the rest, so that no element moves.
  const slots = canvas?.kept.length ? [...new Set([...tabIds, ...canvas.kept])].sort((a, b) => a - b) : tabIds;

  return (
    // `isolate` keeps the peek's layers (`z-1` to `z-3`) ordered among the
    // tabs alone, under what is over the window, such as a download's badge.
    // A size container, whose size a page keeps in a half (split-drop-frame.ts).
    <motion.div
      ref={box}
      style={fullScreen ? undefined : canvas?.style}
      className="relative isolate flex min-h-0 min-w-0 flex-1 [container-type:size]"
    >
      {/* Under the tabs, as the page's frame slides over it. */}
      <DropHalf preview={preview} halfOf={halfOf} layer="hole" />
      {slots.map((id) => {
        const inFront = id === shownPeek?.tab;
        const visible = fullScreen
          ? id === active
          : inFront ||
            (row
              ? canvas!.drawn.has(id)
              : shownSplit
                ? id === shownSplit.first || id === shownSplit.second
                : id === laidOut);
        const inFullScreen = fullScreen && visible;
        // A peek's card, hidden too, but not a peek in full screen, which has the window.
        const asPeek = !inFullScreen && peekTabs.has(id);
        // Its place on the canvas, kept while hidden, so its page keeps its size.
        const column = inFullScreen || asPeek ? undefined : canvas?.columns.get(id);
        const tabSplit = inFullScreen || asPeek || column ? undefined : splitByTab.get(id);
        // The page a dragged tab would split with takes the half the tab doesn't.
        const dropped = preview?.tab === id && visible && !tabSplit ? droppedHalf(preview.side) : undefined;
        const previewHalf: Half | undefined = dropped && (dropped.half === "first" ? "second" : "first");
        const stacked = tabSplit?.split.stacked ?? dropped?.stacked ?? false;
        const ratio = tabSplit
          ? dragged?.split === tabSplit.split.id
            ? dragged.ratio
            : tabSplit.split.ratio
          : undefined;
        const surface: Surface = inFullScreen ? "fullScreen" : bare ? "bare" : "card";
        const bar = surface === "card" && setting === "top";
        const join =
          visible && surface === "card" && !margins
            ? column
              ? columnEdges(column, besidePanel)
              : joinEdges(tabSplit?.side ?? previewHalf, stacked, besidePanel)
            : undefined;
        return (
          <TabSlot
            key={id}
            id={id}
            hidden={!visible}
            inFront={inFront}
            // A peek covers the whole canvas, and so every column of it drawn.
            behindPeek={inFullScreen ? undefined : row && column && visible ? shownPeek?.tab : peekBehind.get(id)}
            frame={asPeek ? PEEK_FRAME : undefined}
            slotRef={inFront ? peekCard : undefined}
            active={visible && id === active}
            surface={surface}
            bar={bar}
            tinted={bar && matchPageColour}
            join={join}
            column={column}
            outOfSight={row !== null && row.tabs.includes(id) && !canvas!.inSight.has(id)}
            splitSide={tabSplit?.side}
            splitStacked={stacked}
            splitRatio={ratio}
            previewHalf={previewHalf}
            onOpenCommandBar={visible && bar ? onOpenCommandBar : undefined}
            onPictured={canvas?.pictured}
            onResized={canvas?.resized}
          />
        );
      })}
      {shownSplit && shownRatio !== undefined && !shownPeek && (
        <SplitDivider
          boxExtent={boxExtent}
          split={shownSplit}
          ratio={shownRatio}
          onDrag={(ratio) => setDrag({ split: shownSplit.id, ratio })}
          onEnd={() => {
            if (dragged?.split !== shownSplit.id) return setDrag(null);
            splits.setRatio(shownSplit.id, dragged.ratio, false);
            setDrag({ ...dragged, from: shownSplit.ratio });
          }}
        />
      )}
      {canvas && row && !shownPeek && (
        <>
          {/* Where a page is cut off beside the strip, over its edge. */}
          <motion.div
            aria-hidden
            style={{ opacity: canvas.cut }}
            className="pointer-events-none absolute inset-y-0 left-0 z-1 w-px bg-separator transition-opacity duration-100"
          />
          <CanvasScrollbar key={row.id} row={row} scrollTo={canvas.scrollTo} />
        </>
      )}
      {/* Over the peek's card, under its buttons (peek/peek.css). */}
      <canvas ref={peekCanvas} aria-hidden className="no-drag pointer-events-none absolute inset-0 z-2 size-full" />
      {shownPeek && (
        <PeekCover
          key={shownPeek.tab}
          peek={shownPeek}
          closed={closing.closed}
          canSplit={!split}
          join={boxJoin}
          card={peekCard}
          canvas={peekCanvas}
          onPictured={closing.pictured}
        />
      )}
      {/* While a tab is dragged from the sidebar, over the page it would
          split with: not a page already in a split, which has no third
          side, nor a canvas's, a peek, nor one in full screen or a Mini Wren's. */}
      {active !== null && !fullScreen && !bare && !row && !shownSplit && !shownPeek && (
        <SplitDrop
          tab={active}
          shown={preview?.tab === active ? preview.side : null}
          onPreview={splitPreview.show}
          onLand={splitPreview.land}
        />
      )}
      <DropHalf preview={preview} halfOf={halfOf} layer="card" />
      {active === null && !row && <div className={cn("no-drag absolute inset-0", bare ? "bg-card" : "card empty")} />}
    </motion.div>
  );
}

// The width of `box`, or its height if `stacked`, as it changes, while a
// split's divider is shown (`stacked` is set); 0 otherwise. Measured here, as
// the box's own component: a child's layout effect runs as the box first
// mounts, before React sets its ref.
function useBoxExtent(box: RefObject<HTMLDivElement | null>, stacked: boolean | undefined) {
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

// A tab kept in a hidden <wren-view> is already `in_element`, so Chromium
// sends no IN_ELEMENT change when it becomes active. Gives it the keyboard
// once React has removed `hidden`; a brand-new tab gets it on IN_ELEMENT
// (ipc/changes.rs).
function useFocusActiveTab(active: number | null, enabled: boolean) {
  const lastActive = useRef<number | null>(active);
  useEffect(() => {
    const previous = lastActive.current;
    lastActive.current = active;
    if (hasApp && enabled && active !== null && active !== previous) {
      void appWindow.giveBackKeyboard().catch(logFailure);
    }
  }, [active, enabled]);
}

// The tabs that are peeks, and which peek each tab behind one is behind:
// the tab that opened it, and the other side of that tab's split, which the
// peek covers too. A hidden peek counts as the shown one does. Its card keeps
// its size, so its page never lays itself out again as it is switched back
// to. The tabs behind it stay darkened, so they don't darken again then
// (peek/peek.css).
function peekPlaces(
  peeks: readonly Peek[],
  splitByTab: Map<number, SplitPlace>
): { peekTabs: Set<number>; peekBehind: Map<number, number> } {
  const peekTabs = new Set<number>();
  const peekBehind = new Map<number, number>();
  for (const peek of peeks) {
    peekTabs.add(peek.tab);
    const split = splitByTab.get(peek.behind)?.split;
    for (const id of split ? [split.first, split.second] : [peek.behind]) peekBehind.set(id, peek.tab);
  }
  return { peekTabs, peekBehind };
}

// The half of a split a tab dropped on `side` of a page takes, and whether
// the split is stacked: the left or the top is the first.
function droppedHalf(side: SplitSide): { half: Half; stacked: boolean } {
  return {
    half: side === "left" || side === "top" ? "first" : "second",
    stacked: side === "top" || side === "bottom"
  };
}

// The card edges of a card on `half` of a split, or of a lone one, that meet
// another card (the split's other half or the side panel), square only when
// Window Margins is off (card.css).
function joinEdges(half: Half | undefined, stacked: boolean, besidePanel: boolean): string | undefined {
  const edges: Edge[] = [];
  if (half) {
    if (stacked) {
      edges.push(half === "first" ? "bottom" : "top");
      if (besidePanel) edges.push("right");
    } else if (half === "first") {
      edges.push("right");
    } else {
      edges.push("left");
      if (besidePanel) edges.push("right");
    }
  } else if (besidePanel) {
    edges.push("right");
  }
  return edges.length > 0 ? edges.join(" ") : undefined;
}

// The same for a card on the canvas, which meets the columns beside it.
function columnEdges({ before, after }: Column, besidePanel: boolean): string | undefined {
  const edges: Edge[] = [...(before ? (["left"] as const) : []), ...(after || besidePanel ? (["right"] as const) : [])];
  return edges.join(" ") || undefined;
}

// Whole-pixel placement for a side of a split; non-split tabs fill `inset-0`.
function splitExtent(ratio: number) {
  return `round(nearest, calc((100% - ${DIVIDER}px) * ${ratio}), 1px)`;
}

// An even split's half as insets from the box's sides, the same box as
// `slotStyle`'s, which a frame slides between (split-drop-frame.ts).
function halfInsets(half: Half, stacked: boolean): CSSProperties {
  const first = splitExtent(0.5);
  const [start, end] = stacked ? (["top", "bottom"] as const) : (["left", "right"] as const);
  const across = stacked ? { left: 0, right: 0 } : { top: 0, bottom: 0 };
  return half === "first"
    ? { ...across, [start]: 0, [end]: `calc(100% - ${first})` }
    : { ...across, [start]: `calc(${first} + ${DIVIDER}px)`, [end]: 0 };
}

function slotStyle(side: Half | undefined, stacked: boolean, ratio: number | undefined): CSSProperties | undefined {
  if (!side || ratio === undefined) return undefined;
  const first = splitExtent(ratio);
  const second = `calc(100% - ${DIVIDER}px - ${first})`;
  if (stacked) {
    return side === "first"
      ? { left: 0, right: 0, top: 0, height: first }
      : { left: 0, right: 0, bottom: 0, height: second };
  }
  return side === "first"
    ? { top: 0, bottom: 0, left: 0, width: first }
    : { top: 0, bottom: 0, right: 0, width: second };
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
  const offset = splitExtent(ratio);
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
        splits.setRatio(split.id, next, true);
      }}
      onEnd={onEnd}
    />
  );
}

// One tab's persistent slot. Keeps the exact same wrapper hierarchy around
// <wren-view> whether visible or hidden so React never unmounts the element,
// and mounts no tab subscriptions or chrome while hidden.
const TabSlot = memo(function TabSlot({
  id,
  hidden,
  inFront,
  behindPeek,
  frame,
  slotRef,
  active,
  surface,
  bar,
  tinted,
  join,
  column,
  outOfSight,
  splitSide,
  splitStacked,
  splitRatio,
  previewHalf,
  onOpenCommandBar,
  onPictured,
  onResized
}: {
  id: number;
  hidden: boolean;
  /** A peek's, in front of the tab behind it. */
  inFront: boolean;
  /** The tab of the peek it is behind, which darkens it (peek/peek.css), hidden or not. */
  behindPeek?: number;
  /** Where it sits in the box when not in a split, if not filling it: a peek's card, hidden or not. */
  frame?: CSSProperties;
  /** The slot's element: a peek's, which its cover moves. */
  slotRef?: RefObject<HTMLDivElement | null>;
  /** The active tab's, which the find bar is on. */
  active: boolean;
  surface: Surface;
  /** The address bar sits atop the page (reserves its height while hidden too). */
  bar: boolean;
  /** The bar takes the colour along its page's top, as Match Page Colour in Settings says. */
  tinted: boolean;
  /** The card's edges that meet another card: the split's other side, or the side panel. */
  join?: string;
  /** Its place on the canvas, in a window laid out as a stack. */
  column?: Column;
  /** It is drawn ahead, past the side of the canvas (card.css). */
  outOfSight: boolean;
  splitSide?: Half;
  splitStacked: boolean;
  splitRatio?: number;
  /** The half it takes in the split a dragged tab would make with it (split-drop.tsx), stacked as `splitStacked` says. */
  previewHalf?: Half;
  /** With it, the page has its address bar atop it, whose address opens this. */
  onOpenCommandBar?: () => void;
  /** Its tab has closed, on the canvas, and it shows its page's last frame, if there is one. */
  onPictured?: (tab: number) => void;
  /** Its page has drawn at the width it is held at as its column takes a new one. */
  onResized?: (tab: number) => void;
}) {
  const ownSlot = useRef<HTMLDivElement>(null);
  const slot = slotRef ?? ownSlot;
  // Kept here, as the slot outlasts its bar, which goes while the tab is hidden.
  const topColour = useTopColour(id, tinted && !hidden);
  // Its page keeps its size as its frame slides into its half and back,
  // clipped there, so it is not laid out again.
  const keepsSize = useDropFrame(
    slot,
    previewHalf && `${previewHalf}-${splitStacked ? "stacked" : "side-by-side"}`,
    splitSide !== undefined
  );
  const style =
    (previewHalf
      ? halfInsets(previewHalf, splitStacked)
      : column
        ? columnStyle(column)
        : slotStyle(splitSide, splitStacked, splitRatio)) ?? frame;
  // On the canvas, its page's last frame as its tab closes, drawn in the page's
  // place while the slot leaves (canvas/closing.ts).
  const [lastFrame, setLastFrame] = useState<ImageBitmap | null>(null);
  useClosePicture(
    slot,
    (picture) => {
      setLastFrame(picture);
      onPictured?.(id);
    },
    column !== undefined && !inFront
  );
  useHeldPage(slot, column?.resize, () => onResized?.(id));
  const frameClass = hidden ? "" : surface === "fullScreen" ? "bg-black" : surface === "bare" ? "bg-card" : "card";
  return (
    <div
      ref={slot}
      style={style}
      data-behind-peek={behindPeek}
      data-out-of-sight={outOfSight ? "" : undefined}
      className={cn(
        "tab-slot absolute flex min-h-0 min-w-0",
        !style && "inset-0",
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
                closable={splitSide !== undefined || column?.before || column?.after}
                topColour={tinted ? topColour : null}
                onOpenCommandBar={onOpenCommandBar}
              />
            )
          ))}
        {/* The page, with the card's corners below the bar, and all four without one. */}
        <div
          // A peek's, which keeps its size as its frame grows round it (peek/motion.ts).
          data-peek-page={inFront ? "" : undefined}
          style={keepsSize ? keptPage(bar) : undefined}
          className={cn("relative min-h-0 flex-1", bar ? "rounded-b-[inherit]" : "rounded-[inherit]")}
        >
          {/* Its colour until it draws (card.css), a peek's its own (peek/peek.css). */}
          <div className={cn("page-under", inFront && "peek-under")} />
          <wren-view
            data-id={`tab-${id}`}
            hidden={hidden}
            // A press in a page of the canvas makes its tab the active one.
            // Chromium does so itself for a split's two alone.
            onFocus={column && !hidden && !active ? () => void browser.activate(id).catch(logFailure) : undefined}
            // Cut off by the card as that takes a new width (canvas/resizing.ts).
            style={column?.resize && heldPage(column.resize)}
            className="absolute inset-0 block rounded-[inherit]"
          />
          {lastFrame && <LastFrame picture={lastFrame} />}
          {!hidden && <TabOverlays id={id} surface={surface} line={inFront} />}
          {!hidden && active && <FindBar tab={id} />}
        </div>
        {/* A peek's edge, over its page and its bar (peek/peek.css). */}
        {inFront && <div className="peek-edge" />}
      </div>
      {/* On a split's side, or a page of the canvas. Over the card's shadow,
          which would dim it. */}
      {(column || splitSide) && !hidden && <div className="card-glow" data-active={active ? "" : undefined} />}
    </div>
  );
});

// Drawn once, and then let go of, as it holds GPU memory until it is.
function LastFrame({ picture }: { picture: ImageBitmap }) {
  const canvas = useRef<HTMLCanvasElement>(null);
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
      width={picture.width}
      height={picture.height}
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
  topColour,
  onOpenCommandBar
}: {
  id: number;
  active: boolean;
  closable?: boolean;
  topColour: string | null;
  onOpenCommandBar: () => void;
}) {
  const tab = useTab(id);
  return tab ? (
    <PageAddressBar
      tab={tab}
      active={active}
      closable={closable}
      // A crashed tab shows Wren's own page, not the one the colour was read from.
      topColour={tab.crashed ? null : topColour}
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
