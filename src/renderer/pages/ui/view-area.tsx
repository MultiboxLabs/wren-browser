// The view area, a zone of the browser's window (browser-window.tsx): the
// pages, and the side panel at their right, with the gap round them, and over
// their top right corner the window's buttons, where they go there.

import { motion, type MotionStyle, type MotionValue, useMotionTemplate, useTransform } from "motion/react";
import type { Canvas } from "@/features/canvas/canvas";
import { CanvasOver } from "@/features/canvas/over";
import type { OmniboxState } from "@/features/omnibox/shown";
import { SidePanel } from "@/features/tab-view/side-panel";
import { TabView } from "@/features/tab-view/tab-view";
import { type Corner, PageControls } from "@/features/window/page-controls";
import { useTabShape } from "@/stores/browser";
import { useSidePanel } from "@/stores/page";
import { pageInset, useWindowMargins } from "@/features/window/margins";
import { splitOf } from "@/stores/tabs";
import { useButtonPlaces } from "@/features/window/window-buttons";

export function ViewArea({
  insetTop,
  taken,
  past,
  canvas,
  omnibox
}: {
  /** The gap above the page. */
  insetTop: number;
  /** How much of that gap the top bar above it takes up, as it comes out. */
  taken: MotionValue<number>;
  /** How far past the window's right edge the Library's rail pushes it. */
  past: MotionValue<number>;
  /** Where the pages go in a window laid out as a stack; null in one with a sidebar. */
  canvas: Canvas | null;
  omnibox: OmniboxState;
}) {
  const margins = useWindowMargins();
  const inset = pageInset(margins);
  // As tall as all the room there is with no bar above it, whatever a bar that
  // comes out leaves: that pushes it down, past the window's bottom, and its
  // pages keep their size. What the bar takes of the gap comes off both.
  const paddingTop = useTransform(() => insetTop - taken.get());
  const height = useMotionTemplate`calc(100% - ${taken}px)`;
  const pageInsetTop = useMotionTemplate`${paddingTop}px`;
  // The Library's rail pushes it right in the same way: it is as much wider
  // than the room left of the window's edge.
  const marginRight = useTransform(() => -past.get());
  // The window's buttons stay at its edge meanwhile, so the bar under them
  // leaves as much more room (features/window/page-controls.tsx).
  const controlsRoom = useMotionTemplate`calc(var(--window-controls) + ${past}px)`;
  const buttonsHere = useButtonPlaces().windows === "page";
  const { id: browser, splits, peeks, active, fullScreen: fullScreenTab } = useTabShape();
  const sidePanel = useSidePanel();
  const fullScreen = fullScreenTab !== null;
  const panelShown = browser !== null && sidePanel !== null && !fullScreen;
  const shown = fullScreenTab ?? active;
  // While a peek is active, the tab behind it is laid out as if it were,
  // and the peek goes in front of it.
  const peek = fullScreen ? undefined : peeks.find((peek) => peek.tab === shown);
  const laidOut = peek?.behind ?? shown;
  const split = splitOf(splits, laidOut);
  // What the window's buttons are over, which alone leaves room for them.
  const corner: Corner | null =
    !buttonsHere || fullScreen ? null : panelShown ? "panel" : laidOut === null ? "empty" : "page";

  return (
    <>
      {/* The gap round the page, on its left too while the sidebar is away
          (`slot` in sidebar/motion.ts), which its cards' corners take off the
          window's (card.css). */}
      <motion.main
        id="view-area"
        className="flex min-w-0 shrink-0"
        // How the cards look with a gap round them (card.css), not the gap, which is the padding below.
        data-cards-apart={margins && !fullScreen ? "" : undefined}
        style={
          {
            height,
            paddingTop,
            marginRight,
            ...(corner && { "--window-controls-room": controlsRoom }),
            ...(!fullScreen && {
              paddingRight: inset,
              paddingBottom: inset,
              "--page-inset": `${inset}px`,
              // As a canvas reaches up over the gap above the pages (canvas/layout.ts).
              "--page-inset-top": pageInsetTop
            })
          } as MotionStyle
        }
      >
        <TabView
          active={shown}
          split={split}
          peek={peek}
          arranged={canvas?.arranged}
          over={canvas && <CanvasOver canvas={canvas} />}
          fullScreen={fullScreen}
          besidePanel={panelShown}
          underButtons={corner === "page"}
          omniboxOpen={omnibox.shown !== null}
          // In the middle of the window, as if there were no address bar.
          onOpenCommandBar={() => omnibox.toggle("current", true)}
        />
        {panelShown && <SidePanel browser={browser} panel={sidePanel} underButtons={corner === "panel"} />}
      </motion.main>
      {/* Beside it, not in it, as the Library's rail pushes it past the window's edge. */}
      {corner && <PageControls corner={corner} tab={laidOut} />}
    </>
  );
}
