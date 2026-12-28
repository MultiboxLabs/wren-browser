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
// Which tabs are drawn, and where, is the window's layout's to say if it arranges
// its pages itself (`Arranged`, placement.ts), as a stack does on its canvas
// (canvas/canvas.ts). In any other it is the active tab, or its split (split.tsx).
// A peek and a page in full screen go over either.
// A tab dragged from the sidebar to an edge of the page shows the split a
// drop would make (split-drop.tsx): the page takes the other half, at its
// own size, clipped, and the dragged tab's half is drawn beside it.

import { motion, type MotionStyle } from "motion/react";
import { type ReactNode, useEffect, useRef } from "react";
import { useClosingPeek } from "@/features/peek/closing";
import { PeekCover } from "@/features/peek/peek";
import { peekPlaces } from "@/features/peek/places";
import { appWindow, hasApp, type Peek, type TabSplit } from "@/ipc";
import { useAddressBar } from "@/features/address/address-bar";
import { useWindowPeeks, useWindowSplits, useWindowTabIds } from "@/stores/browser";
import { useWindowMargins } from "@/features/window/margins";
import { cn } from "@/utils/cn";
import { logFailure } from "@/utils/log";
import { type Arranged, joinOf, WHOLE } from "./placement";
import { laidBy, type SlotContext, slotOf } from "./slots";
import { HALVES, useSplits } from "./split";
import { DropHalf, type HalfOf, SplitDrop, useSplitPreview } from "./split-drop";
import { TabSlot } from "./tab-slot";

export function TabView({
  active,
  split,
  peek,
  arranged = null,
  over,
  fullScreen = false,
  bare = false,
  besidePanel = false,
  underButtons = false,
  omniboxOpen = false,
  onOpenCommandBar
}: {
  /** The active tab's ID, or the tab in full screen; null while the space has none. */
  active: number | null;
  /** The split of the tab laid out, the active one or the tab behind its peek, if it is in one. */
  split?: TabSplit;
  /** The active tab's peek, if it is one: the tab behind it is laid out, and it goes in front. */
  peek?: Peek;
  /** Where the pages go in a window whose layout arranges them itself; none in any other. */
  arranged?: Arranged | null;
  /** What that layout draws over its pages, while they show and no peek covers them. */
  over?: ReactNode;
  fullScreen?: boolean;
  /** Edge to edge, with no card round it, and the line along its top to show its loading: a Mini Wren's. */
  bare?: boolean;
  /** The side panel is at the page's right, which its cards meet. */
  besidePanel?: boolean;
  /** The window's buttons are over the end of its page's address bar. */
  underButtons?: boolean;
  /** The omnibox is open over the window, so switching tabs does not take the keyboard from it. */
  omniboxOpen?: boolean;
  /** What a click on the address atop a page opens; with none, no page has an address bar atop it. */
  onOpenCommandBar?: () => void;
}) {
  const windowTabIds = useWindowTabIds();
  const windowSplits = useWindowSplits();
  const windowPeeks = useWindowPeeks();
  const setting = useAddressBar();
  const margins = useWindowMargins();
  const box = useRef<HTMLDivElement>(null);
  // The peek's card, which its cover moves, and the canvas it is drawn in
  // on its way, kept here so it draws the peek going after it has closed.
  const peekCard = useRef<HTMLDivElement>(null);
  const peekCanvas = useRef<HTMLCanvasElement>(null);
  // The layout's own pages show, a split's two among them as any others.
  const laid = laidBy(arranged, fullScreen);
  const shownSplit = !fullScreen && !bare && !laid ? split : undefined;
  const closing = useClosingPeek(!fullScreen && !bare ? peek : undefined, windowTabIds, windowPeeks);
  const { peek: shownPeek, tabIds } = closing;
  // The split a tab dragged over the page would make with it.
  const splitPreview = useSplitPreview(shownSplit !== undefined);
  const { preview } = splitPreview;
  // The tab laid out as the window's: the active one, or the one behind its peek.
  const laidOut = shownPeek?.behind ?? active;
  const { places: splitPlaces, divider } = useSplits(windowSplits, shownPeek ? undefined : shownSplit, box);
  // The edges of the whole box that meet another card, as a lone tab's
  // card's would: the peek's card, opening out to fill it, takes its look.
  const boxJoin = !margins ? joinOf(WHOLE, besidePanel) : undefined;
  // The dropped tab's half of a split, with the corners that meet the other
  // square without margins.
  const halfOf: HalfOf = (side) => ({
    style: HALVES[side].style!,
    join: !margins ? joinOf(HALVES[side], besidePanel) : undefined
  });

  useFocusActiveTab(active, !bare && !omniboxOpen);

  // Every peek across the window's spaces, the hidden ones too, and the one
  // that has just closed.
  const { peekTabs, peekBehind } = peekPlaces(bare ? [] : closing.peeks, windowSplits);
  const context: SlotContext = {
    active,
    laidOut,
    split: shownSplit,
    peek: shownPeek?.tab,
    peekTabs,
    peekBehind,
    splitPlaces,
    arranged,
    preview,
    fullScreen,
    bare,
    margins,
    besidePanel,
    underButtons,
    barAtop: setting === "top"
  };
  // Those that have closed too, while their pages leave, in the same
  // order as the rest, so that no element moves.
  const slots = arranged?.kept.length ? [...new Set([...tabIds, ...arranged.kept])].sort((a, b) => a - b) : tabIds;

  return (
    // `isolate` keeps the peek's layers (`z-1` to `z-3`) ordered among the
    // tabs alone, under what is over the window, such as a download's badge.
    // A size container, whose size a page keeps in a half (split-drop-frame.ts).
    <motion.div
      ref={box}
      // Motion leaves a value it no longer has on the element, so a layout's clip
      // is undone, not only left out: it would cut the card's shadow off.
      style={
        {
          clipPath: "none",
          ...(!fullScreen && arranged?.style),
          // A peek stands clear of the window's buttons, which stay over the bar behind it.
          ...(underButtons && { "--peek-below": "var(--spacing-page-bar)" })
        } as MotionStyle
      }
      className="relative isolate flex min-h-0 min-w-0 flex-1 [container-type:size]"
    >
      {/* Under the tabs, as the page's frame slides over it. */}
      <DropHalf preview={preview} halfOf={halfOf} layer="hole" />
      {slots.map((id) => {
        const slot = slotOf(id, context);
        return (
          <TabSlot
            key={id}
            id={id}
            hidden={!slot.visible}
            inFront={slot.inFront}
            place={slot.place}
            behindPeek={slot.behindPeek}
            slotRef={slot.inFront ? peekCard : undefined}
            active={slot.visible && id === active}
            surface={slot.surface}
            bar={slot.bar}
            underButtons={slot.underButtons}
            join={slot.join}
            ahead={slot.ahead}
            half={slot.half}
            onOpenCommandBar={slot.visible && slot.bar ? onOpenCommandBar : undefined}
            onPictured={slot.arranged ? arranged?.onPictured : undefined}
            onHeld={slot.arranged ? arranged?.onHeld : undefined}
            gripOf={slot.arranged ? arranged?.gripOf : undefined}
          />
        );
      })}
      {divider}
      {laid && !shownPeek && over}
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
          side, nor one the layout arranges, a peek, nor one in full screen or a Mini Wren's. */}
      {active !== null && !fullScreen && !bare && !laid && !shownSplit && !shownPeek && (
        <SplitDrop
          tab={active}
          shown={preview?.tab === active ? preview.side : null}
          onPreview={splitPreview.show}
          onLand={splitPreview.land}
        />
      )}
      <DropHalf preview={preview} halfOf={halfOf} layer="card" />
      {active === null && !laid && <div className={cn("no-drag absolute inset-0", bare ? "bg-card" : "card empty")} />}
    </motion.div>
  );
}

// A tab kept in a hidden <wren-view> is already `in_element`, so Chromium
// sends no IN_ELEMENT change when it becomes active. Gives it the keyboard
// once React has removed `hidden`; a brand-new tab gets it on IN_ELEMENT
// (tabs/input.rs).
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
