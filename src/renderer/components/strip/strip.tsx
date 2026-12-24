// The strip at the left of a window laid out as a stack (state/layout-mode.ts):
// the open tabs of the window's space, by their icons. Tabs that belong
// together, a group's or a split's, share a pill, and any other has one of its
// own (`openStacks`). A press selects a tab, and a middle click closes it.
// After them, a plus opens a new one.

import { Plus } from "lucide-react";
import { motion, type MotionValue, useTransform } from "motion/react";
import { useRef } from "react";
import { SideIcon } from "@/components/icons/side-icon";
import type { OmniboxState } from "@/components/omnibox/shown";
import { closeSide } from "@/components/sidebar/item-actions";
import { useRevealActive } from "@/components/sidebar/reveal";
import { Button } from "@/components/ui/button";
import { pressHandlers } from "@/components/ui/press";
import { browser } from "@/ipc";
import { useNoneSelected, useTabShape } from "@/state/browser";
import { itemKey, openStacks, sideTitle, type TabItem, useItems, useSelectedOf, useSides } from "@/state/items";
import { pageInset, useWindowMargins } from "@/state/margins";
import { usePinsOf } from "@/state/pins";
import { useSpace } from "@/state/space";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";

// The gap above its first pill at least, for a window with no margins.
const PADDING = 8;

// A tab's button, and the plus in line with them.
const TILE = "grid size-8 place-items-center rounded-tile";

export function Strip({
  barBottom,
  omnibox
}: {
  /** How far down the window the top bar above it reaches. */
  barBottom: MotionValue<number>;
  omnibox: OmniboxState;
}) {
  // It starts level with the page: right under the bar, whose room is the gap,
  // and with no bar, as far in as the page.
  const gap = Math.max(pageInset(useWindowMargins()), PADDING);
  const paddingTop = useTransform(() => Math.max(0, gap - barBottom.get()));
  const { space, profile } = useSpace();
  const pins = usePinsOf(space, profile);
  const stacks = openStacks(useItems(pins.favorites, pins.pinned));
  // While the omnibox for a new tab is open, the plus is the selected one, and
  // no tab's is, as in the sidebar.
  const newTabOpen = omnibox.shown?.target === "new-tab";
  useNoneSelected(newTabOpen);
  const scroller = useRef<HTMLDivElement>(null);
  useRevealActive(scroller, useTabShape().selected ?? undefined, true);
  return (
    <motion.nav
      id="strip"
      aria-label={strings.sidebar.strip.label}
      style={{ paddingTop }}
      // A pill, with 8 points on each side, the right ones the gap to the page.
      className="flex w-13 shrink-0 flex-col items-center gap-2 pb-2"
    >
      {stacks.length > 0 && (
        <div ref={scroller} className="flex min-h-0 flex-col gap-2 overflow-y-auto scrollbar-none">
          {stacks.map((stack) => (
            <div key={stack.key} className="flex shrink-0 flex-col gap-0.5 rounded-surface-small bg-fill p-0.5">
              {stack.tabs.map((item) => (
                <StripTab key={itemKey(item)} item={item} />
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
        onClick={() => omnibox.toggle("new-tab")}
      />
    </motion.nav>
  );
}

/** A tab's button, or a split's two, one for each page. */
function StripTab({ item }: { item: TabItem }) {
  const sides = useSides(item);
  const selected = useSelectedOf(item);
  return sides.map((side, at) => {
    const { tab } = side;
    if (!tab) return null;
    const active = tab.id === selected;
    return (
      <Button
        key={tab.id}
        shape="none"
        label={sideTitle(side)}
        tooltipSide="right"
        aria-current={active || undefined}
        data-active-tab={active ? "" : undefined}
        // Lit as the sidebar's selected row is.
        pressed={active}
        className={cn(TILE, active && "bg-selected")}
        {...pressHandlers(
          () => void browser.activate(tab.id),
          () => closeSide(item, at)
        )}
      >
        <SideIcon side={side} />
      </Button>
    );
  });
}
