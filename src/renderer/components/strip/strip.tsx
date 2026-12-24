// The strip at the left of a window laid out as a stack (state/layout-mode.ts):
// the open tabs of the window's space, by their icons. The tabs of a
// row share a pill (state/rows.ts), as they are side by side on the canvas. A
// press selects a tab, and a middle click closes it. After them, a plus opens a
// tab in a row of its own.

import { Plus } from "lucide-react";
import { motion, type MotionValue, useTransform } from "motion/react";
import { useRef } from "react";
import { Favicon } from "@/components/icons/favicon";
import type { OmniboxState } from "@/components/omnibox/shown";
import { useRevealActive } from "@/components/sidebar/reveal";
import { Button } from "@/components/ui/button";
import { pressHandlers } from "@/components/ui/press";
import { browser } from "@/ipc";
import { useNoneSelected, useSelected, useTab, useTabShape } from "@/state/browser";
import { pageInset, useWindowMargins } from "@/state/margins";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";

// The gap above its first pill at least, for a window with no margins.
const PADDING = 8;

// A tab's button, and the plus in line with them.
const TILE = "grid size-8 place-items-center rounded-tile";

export function Strip({
  onReveal,
  barBottom,
  omnibox
}: {
  /** Scrolls the canvas to a tab, as a press on the active one changes no tab that would. */
  onReveal: (tab: number) => void;
  /** How far down the window the top bar above it reaches. */
  barBottom: MotionValue<number>;
  omnibox: OmniboxState;
}) {
  // It starts level with the page: right under the bar, whose room is the gap,
  // and with no bar, as far in as the page.
  const gap = Math.max(pageInset(useWindowMargins()), PADDING);
  const paddingTop = useTransform(() => Math.max(0, gap - barBottom.get()));
  // While the omnibox it opens is, the plus is the selected one, and no tab is,
  // as in the sidebar.
  const newTabOpen = omnibox.shown?.target === "new-row";
  useNoneSelected(newTabOpen);
  const { rows, selected } = useTabShape();
  const scroller = useRef<HTMLDivElement>(null);
  useRevealActive(scroller, selected ?? undefined, true);
  return (
    <motion.nav
      id="strip"
      aria-label={strings.sidebar.strip.label}
      style={{ paddingTop }}
      // A pill, with 8 points on each side. The pages rest at its right edge, and
      // are cut off there as the canvas moves.
      // First in the row, though after the pages in the document: the later of two
      // boxes that overlap says whether a press moves the window, and a page
      // scrolled off to the left still has its box here, cut off but not gone.
      className="order-first flex w-13 shrink-0 flex-col items-center gap-2 pb-2"
    >
      {rows.length > 0 && (
        <div ref={scroller} className="flex min-h-0 flex-col gap-2 overflow-y-auto scrollbar-none">
          {rows.map(({ id, tabs }) => (
            <div key={id} className="flex shrink-0 flex-col gap-0.5 rounded-surface-small bg-fill p-0.5">
              {tabs.map((tab) => (
                <StripTab key={tab} id={tab} onReveal={onReveal} />
              ))}
            </div>
          ))}
        </div>
      )}
      <Button
        variant="quiet"
        shape="none"
        icon={Plus}
        iconSize={18}
        label={strings.sidebar.tabs.newTab}
        tooltipSide="right"
        pressed={newTabOpen}
        className={TILE}
        onClick={() => omnibox.toggle("new-row")}
      />
    </motion.nav>
  );
}

function StripTab({ id, onReveal }: { id: number; onReveal: (tab: number) => void }) {
  const tab = useTab(id);
  const active = useSelected([id]) !== undefined;
  if (!tab) return null;
  return (
    <Button
      shape="none"
      label={tab.title}
      tooltipSide="right"
      aria-current={active || undefined}
      data-active-tab={active ? "" : undefined}
      // Lit as the sidebar's selected row is.
      pressed={active}
      className={cn(TILE, active && "bg-selected")}
      {...pressHandlers(
        () => {
          if (active) onReveal(id);
          else void browser.activate(id);
        },
        () => void browser.close(id)
      )}
    >
      <Favicon url={tab.url} icon={tab.favicon} />
    </Button>
  );
}
