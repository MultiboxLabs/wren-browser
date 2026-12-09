// The omnibox: a field and a list under it, over the window. For
// a new tab (⌘T, the sidebar's New Tab) it opens in the middle of the
// window, empty, and what is chosen opens in a new tab, or switches to the
// tab that has it. For the active tab (⌘L, a click on the address) it opens
// over the sidebar's address field, on the tab's address, and what is
// chosen opens there. In a Mini Wren on the New Tab page it is the window,
// with a button that closes it, and its background moves the window
// (pages/ui/mini-wren.tsx). The field's behaviour is field.ts's, the list's
// items.ts's, and when it is open shown.ts's. It grows from where it opens
// and shrinks back as it closes, as a popover does, so what shows it wraps
// it in AnimatePresence. Filling a Mini Wren, it is the window, and is still.

import { Search, X } from "lucide-react";
import { motion, useIsPresent, useReducedMotion } from "motion/react";
import { useEffect, useRef, useState } from "react";
import type { OmniboxTarget } from "@/ipc";
import { Favicon } from "@/components/favicon";
import { Button } from "@/components/ui/button";
import { POPOVER_OUT } from "@/components/ui/popover";
import { Glyph } from "@/components/ui/glyph";
import { strings } from "@/strings";
import { useOmniboxField } from "./field";
import type { OmniboxTabs } from "./items";
import { OmniboxIcon, OmniboxRow } from "./row";
import { useBrowser } from "@/state/browser";
import { cn } from "@/utils/cn";
import { EASE_OUT, scaleTo } from "@/utils/motion";

/**
 * Where the omnibox is: at the address field's top left; without it in
 * view, in the middle of the window; or filling the window (`"window"`), in
 * a Mini Wren on the New Tab page.
 */
export type OmniboxPlace = { left: number; top: number } | "center" | "window";

// Sizes: as wide always, and as tall as its list, up to five rows,
// the rest a scroll away. Over the address, it is narrower and its field
// shorter. In the middle of the window, its top stays where the tallest
// one's would be, so it grows down as suggestions come. A Mini Wren's window
// on the New Tab page is the middle's size (NEW_TAB_PAGE_SIZE,
// windows/mini_wren/mod.rs), so change the two together.
const sizes = {
  center: { width: 763, maxHeight: 326, field: 62 },
  anchored: { width: 346, maxHeight: 307, field: 49 }
};

// How far the panel dips as it pulses into keyword mode: 1%.
const PULSE_SCALE = 0.99;
// The scale it grows from as it opens, and shrinks to as it closes. Only a
// little, as it opens in place of the address field or over the page.
const OPEN_SCALE = 0.97;
const CLOSED_SCALE = 0.98;
// It opens faster than a popover, its scale done when its fade is, as it
// opens many times a day and is typed in at once. It closes as a popover
// does (POPOVER_OUT).
const OPEN = {
  scale: { type: "spring", duration: 0.15, bounce: 0 },
  opacity: { duration: 0.12, ease: EASE_OUT }
} as const;

export function Omnibox({
  target,
  place,
  onDone
}: {
  target: OmniboxTarget;
  place: OmniboxPlace;
  /**
   * It has closed, or opened what was chosen (`opened`). Filling a Mini
   * Wren, it stays open as what was chosen opens, so only closing calls it.
   */
  onDone: (opened: boolean) => void;
}) {
  // The window's tabs, listed while nothing is typed; the active one's
  // favicon shows while the field holds its address. Filling a Mini Wren,
  // its one tab is the New Tab page it stands for, so it lists none.
  const { tabs: windowTabs, current } = useBrowser();
  const fills = place === "window";
  const tabs: OmniboxTabs = { list: fills ? [] : windowTabs, active: current?.id };
  const input = useRef<HTMLInputElement>(null);
  const { field, items, value, ready, untouched, onChange, onKeyDown, open, close } = useOmniboxField(
    target,
    input,
    tabs,
    fills,
    onDone
  );
  const anchored = typeof place === "object";
  const size = sizes[anchored ? "anchored" : "center"];
  // The field shows the icon of what Return opens: the tab's own while it
  // holds its address, untouched; the selected row's once something is
  // typed; a magnifier while it is empty.
  const tab =
    target === "current" && value && untouched ? tabs.list.find((each) => each.id === tabs.active) : undefined;
  const chosen = value ? items[field.selected] : undefined;
  // Tab enters the selected suggestion's search engine, as the field says.
  const engine =
    !field.keyword && chosen?.type === "suggestion" && chosen.suggestion.keyword ? chosen.suggestion.keywordName : null;

  // Entering a search engine's keyword mode pulses it: a glow of
  // the space's colour (.omnibox-pulse), and a slight dip in scale and
  // back. Both run on the compositor, so the page's work as the mode starts
  // cannot make them stutter: the glow by its layers' opacity, the dip by
  // the `scale` property, apart from the transform Motion opens it with.
  // Filling a window, it does neither: the glow would spread past the
  // window's edges, and the dip would shrink the window's content inside
  // its frame.
  const panel = useRef<HTMLDivElement>(null);
  const dip = useRef<Animation>(null);
  const still = useReducedMotion();
  const [pulses, setPulses] = useState(0);
  useEffect(() => {
    if (!field.keyword || fills) return;
    setPulses((count) => count + 1);
    if (still) return;
    dip.current?.cancel();
    dip.current =
      panel.current?.animate(
        { scale: ["1", String(PULSE_SCALE), "1"], offset: [0, 0.4, 1], easing: ["ease-out", "ease-in-out"] },
        // Eased by halves, so it is lowest at 0.06s.
        { duration: 150 }
      ) ?? null;
  }, [field.keyword?.keyword]);

  // While it goes, the keyboard and the pointer are what is under it.
  const present = useIsPresent();

  return (
    // Over everything, the page too: a press anywhere else closes it.
    <div
      inert={!present}
      className={cn("no-drag fixed inset-0 z-40", !present && "pointer-events-none")}
      onPointerDown={(event) => event.target === event.currentTarget && close()}
    >
      <motion.div
        ref={panel}
        initial={fills ? false : { opacity: 0, ...scaleTo(still, OPEN_SCALE) }}
        animate={{ opacity: 1, ...scaleTo(still, 1), transition: OPEN }}
        exit={fills ? undefined : { opacity: 0, ...scaleTo(still, CLOSED_SCALE), transition: POPOVER_OUT }}
        role="dialog"
        aria-label={target === "new-tab" ? strings.address.omnibox.newTab : strings.address.omnibox.openLocation}
        // Over the window: light or dark as the system is, not the space.
        data-scheme="system"
        data-place={fills ? "window" : undefined}
        style={
          fills
            ? undefined
            : {
                width: `min(${size.width}px, 100vw - 40px)`,
                maxHeight: `min(${size.maxHeight}px, 100vh - 40px)`,
                // It grows from the address field's corner, or down from
                // its top in the middle of the window.
                ...(anchored
                  ? { left: place.left, top: place.top, transformOrigin: "top left" }
                  : { top: `max(20px, 50% - ${size.maxHeight / 2}px)`, transformOrigin: "top center" })
              }
        }
        // Not clipped: the pulse's glow spreads out past its edges. Filling
        // a window, a press that moves on its background moves the window,
        // as its title bar's would; its field, rows and buttons say no-drag.
        className={cn(
          "omnibox surface surface-over-page absolute isolate flex flex-col",
          place === "center" && "left-1/2 -translate-x-1/2",
          fills && "drag inset-0"
        )}
      >
        {pulses > 0 && (
          <span key={pulses} aria-hidden className="omnibox-pulse">
            <span className="omnibox-pulse-flash" />
            <span className="omnibox-pulse-glow" />
          </span>
        )}
        {/* The field: its icon in the rows' icon column, its text where
            theirs starts. */}
        <div
          style={{ height: size.field }}
          className={cn("flex shrink-0 items-center gap-2.25 pl-4.5", anchored ? "pr-3" : "pr-5")}
        >
          <span className="grid size-6 shrink-0 place-items-center">
            {tab ? (
              <Favicon url={tab.url} icon={tab.favicon} />
            ) : chosen ? (
              <OmniboxIcon item={chosen} glyph="text-omnibox-typed" />
            ) : (
              <Glyph icon={Search} size={15} weight="medium" className="text-omnibox-typed" />
            )}
          </span>
          {field.keyword && (
            // The search engine's chip: a pill of the space's
            // colour, glowing.
            <span className="mr-0.5 flex h-6 shrink-0 items-center rounded-full bg-omnibox-selected px-2.5 text-omnibox-row font-medium text-white shadow-omnibox-chip">
              {field.keyword.name}
            </span>
          )}
          <input
            ref={input}
            autoFocus
            value={value}
            readOnly={!ready}
            onChange={onChange}
            onKeyDown={onKeyDown}
            placeholder={field.keyword ? strings.address.omnibox.searchPlaceholder : strings.address.field.placeholder}
            aria-label={strings.address.omnibox.label}
            aria-autocomplete="both"
            aria-controls="omnibox-list"
            spellCheck={false}
            autoCapitalize="off"
            autoCorrect="off"
            className={cn(
              "no-drag min-w-0 flex-1 bg-transparent text-omnibox-typed outline-none select-text selection:bg-omnibox-text-selection placeholder:text-omnibox-placeholder",
              anchored ? "text-omnibox-row" : "text-omnibox-large font-medium"
            )}
          />
          {engine && (
            <span className="flex shrink-0 items-center gap-2.25 text-omnibox-row font-medium text-omnibox-dim">
              {strings.address.omnibox.searchEngine({ engine })}
              <kbd className="grid h-6 place-items-center rounded-control bg-omnibox-tile px-1.25 font-[inherit] text-omnibox-arrow">
                {strings.address.omnibox.tabKey}
              </kbd>
            </span>
          )}
          {fills && (
            <Button
              icon={X}
              iconSize={16}
              label={strings.common.buttons.close}
              onClick={close}
              className="-mr-1.5 bg-omnibox-tile"
            />
          )}
        </div>

        {items.length > 0 && (
          <>
            {!anchored && <div className="mx-2.5 h-px shrink-0 bg-omnibox-separator" />}
            <div
              id="omnibox-list"
              role="listbox"
              className={cn(
                "no-drag flex min-h-0 flex-1 flex-col gap-1 overflow-y-auto px-2 pb-2.5 scrollbar-none",
                anchored ? "scroll-pt-0.5 scroll-pb-2.5 pt-0.5" : "scroll-pt-1.5 scroll-pb-2.5 pt-1.5"
              )}
            >
              {items.map((item, index) => (
                <OmniboxRow
                  key={
                    item.type === "bang"
                      ? "bang"
                      : item.type === "tab"
                        ? `tab-${item.tab.id}`
                        : `suggestion-${item.index}`
                  }
                  item={item}
                  target={target}
                  selected={index === field.selected}
                  onOpen={(how) => open(index, how)}
                />
              ))}
            </div>
          </>
        )}
      </motion.div>
    </div>
  );
}
