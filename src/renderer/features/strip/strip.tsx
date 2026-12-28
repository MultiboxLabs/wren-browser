// The strip at the left of a window laid out as a stack
// (features/window/layout-mode.ts): the open tabs of the window's space, by
// their icons. The tabs of a row share a pill (stores/rows.ts), as they are
// side by side on the canvas. A press selects a tab, a middle click closes
// it, and a drag moves it among the rows (drag.ts). After them, a plus opens
// a tab in a row of its own.

import { Plus } from "lucide-react";
import { motion, type MotionValue, useTransform } from "motion/react";
import { type RefObject, useRef } from "react";
import { Favicon } from "@/components/icons/favicon";
import type { OmniboxState } from "@/features/omnibox/shown";
import { DropMarkView } from "@/features/sidebar/drag/drop-mark";
import { useRevealActive } from "@/hooks/use-reveal-active";
import { Button } from "@/components/ui/button/button";
import { pressHandlers } from "@/utils/press";
import { browser } from "@/ipc";
import { useNoneSelected, useSelected, useTab, useTabShape } from "@/stores/browser";
import { pageInset, useWindowMargins } from "@/features/window/margins";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { PILL_MARK, useStripDrag } from "./drag";
import type { StripLanding } from "./landing";
import { useStripSlide } from "./slide";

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
  const gap = pageInset(useWindowMargins());
  const paddingTop = useTransform(() => Math.max(0, gap - barBottom.get()));
  // While the omnibox it opens is, the plus is the selected one, and no tab is,
  // as in the sidebar.
  const newTabOpen = omnibox.shown?.target === "new-row";
  useNoneSelected(newTabOpen);
  const { rows, selected } = useTabShape();
  const scroller = useRef<HTMLDivElement>(null);
  // By how many tabs are above it too, as a key moves it out of view.
  const above = rows.flatMap(({ tabs }) => tabs).indexOf(selected ?? -1);
  useRevealActive(scroller, `${selected} ${above}`, true);
  useStripSlide(scroller, rows);
  const box = useRef<HTMLDivElement>(null);
  const { dragged, landing, tile, zone } = useStripDrag(scroller);
  return (
    <motion.nav
      id="strip"
      aria-label={strings.sidebar.strip.label}
      {...zone}
      style={{ paddingTop }}
      // A pill, with 8 points on each side. The pages rest at its right edge, and
      // are cut off there as the canvas moves.
      // First in the row, though after the pages in the document: the later of two
      // boxes that overlap says whether a press moves the window, and a page
      // scrolled off to the left still has its box here, cut off but not gone.
      className="order-first flex w-13 shrink-0 flex-col items-center gap-2 pb-2"
    >
      {rows.length > 0 && (
        <div ref={box} className="relative flex min-h-0 flex-col">
          <div ref={scroller} className="relative flex min-h-0 flex-col gap-2 overflow-y-auto scrollbar-none">
            {rows.map(({ id, tabs }, at) => (
              <div
                key={id}
                {...{ [PILL_MARK]: id }}
                className={cn(
                  "flex shrink-0 flex-col gap-0.5 rounded-surface-small p-0.5",
                  landing?.joins === at ? "bg-hover" : "bg-fill"
                )}
              >
                {tabs.map((tab) => (
                  <div key={tab} {...tile(tab)} className={cn(dragged === tab && "opacity-40")}>
                    <StripTab id={tab} onReveal={onReveal} />
                  </div>
                ))}
              </div>
            ))}
          </div>
          {landing && <Mark landing={landing} box={box} />}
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

// Where the tab dragged would land. Over the list, not in it, as it may be past
// its ends, by as much as the box round it here reaches.
function Mark({ landing: { mark }, box }: { landing: StripLanding; box: RefObject<HTMLElement | null> }) {
  const { top, left } = box.current!.getBoundingClientRect();
  return (
    <div className="pointer-events-none absolute inset-x-0 -inset-y-2">
      <DropMarkView mark={{ ...mark, top: mark.top - top + 8, left: mark.left - left }} />
    </div>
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
