// The view area, a zone of the browser's window (browser-window.tsx): the
// pages, and the side panel at their right, with the gap round them.

import { motion, type MotionStyle, type MotionValue, useMotionTemplate } from "motion/react";
import type { OmniboxState } from "@/components/omnibox/shown";
import { SidePanel } from "@/components/tab-view/side-panel";
import { TabView } from "@/components/tab-view/tab-view";
import { useSidePanel, useTabShape } from "@/state/browser";
import { pageInset, useWindowMargins } from "@/state/margins";

export function ViewArea({
  insetTop,
  lowered,
  captionOut,
  omnibox
}: {
  /** The gap above the page. */
  insetTop: number;
  /** How far down the bar that hides by itself puts the cards' tops, as it is out. */
  lowered: MotionValue<number>;
  /** That bar is out, or still on its way back. */
  captionOut: boolean;
  omnibox: OmniboxState;
}) {
  const margins = useWindowMargins();
  const inset = pageInset(margins);
  const pageLowered = useMotionTemplate`${lowered}px`;
  const { id: browser, splits, peeks, active, fullScreen: fullScreenTab } = useTabShape();
  const sidePanel = useSidePanel();
  const fullScreen = fullScreenTab !== null;
  const panelShown = browser !== null && sidePanel !== null && !fullScreen;
  const shown = fullScreenTab ?? active;
  // While a peek is active, the tab behind it is laid out as if it were,
  // and the peek goes in front of it.
  const peek = fullScreen ? undefined : peeks.find((peek) => peek.tab === shown);
  const laidOut = peek?.behind ?? shown;
  const split =
    laidOut === null ? undefined : splits.find((split) => split.first === laidOut || split.second === laidOut);

  return (
    // The gap round the page, on its left too while the sidebar is away
    // (`slot` in sidebar/motion.ts), which its cards' corners take off the
    // window's (card.css).
    <motion.main
      id="view-area"
      className="flex min-h-0 min-w-0 flex-1"
      data-caption-out={captionOut && !fullScreen ? "" : undefined}
      // How the cards look with a gap round them (card.css), not the gap, which is the padding below.
      data-cards-apart={margins && !fullScreen ? "" : undefined}
      style={
        {
          "--page-lowered": pageLowered,
          ...(!fullScreen && {
            paddingTop: insetTop,
            paddingRight: inset,
            paddingBottom: inset,
            "--page-inset": `${inset}px`
          })
        } as MotionStyle
      }
    >
      <TabView
        active={shown}
        split={split}
        peek={peek}
        fullScreen={fullScreen}
        besidePanel={panelShown}
        omniboxOpen={omnibox.shown !== null}
        // In the middle of the window, as if there were no address bar.
        onOpenCommandBar={() => omnibox.toggle("current", true)}
      />
      {panelShown && <SidePanel browser={browser} panel={sidePanel} />}
    </motion.main>
  );
}
