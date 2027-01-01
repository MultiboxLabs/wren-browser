// The omnibox: a field and a list under it, over the window. For
// a new tab (⌘T, the sidebar's New Tab) it opens in the middle of the
// window, empty, and what is chosen opens in a new tab, or switches to the
// tab that has it. For the active tab (⌘L, a click on the address) it opens
// over the sidebar's address field, on the tab's address, and what is
// chosen opens there. In a Mini Wren on the New Tab page it is the window,
// with a button that closes it, and its background moves the window
// (pages/ui/mini-wren.tsx). The field's behaviour is field.ts's, the list's
// items.ts's, and when it is open shown.ts's.

import { Search, X } from "lucide-react";
import { useReducedMotion } from "motion/react";
import { useEffect, useRef, useState } from "react";
import { Favicon } from "@/components/icons/favicon";
import { Button } from "@/components/ui/button/button";
import { Glyph } from "@/components/ui/glyph";
import type { OmniboxTarget } from "@/ipc";
import { useRowsInSight } from "@/hooks/use-rows-in-sight";
import { useBrowser } from "@/stores/browser";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { useOmniboxField } from "./field";
import type { OmniboxItem, OmniboxTabs } from "./items";
import { OmniboxIcon, OmniboxRow, ROW_HEIGHT } from "./row";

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
// windows/mini_wren/mod.rs), so change the two together. `above` is the room
// over the list's first row.
const sizes = {
  center: { width: 763, maxHeight: 326, field: 62, above: 6 },
  anchored: { width: 346, maxHeight: 307, field: 49, above: 2 }
};
// The gap between two of the list's rows, and the room under the last.
const ROWS = { height: ROW_HEIGHT, gap: 4, below: 10 };

/** What a row is kept by as the list changes: a tab's by the tab, and a suggestion's by its place. */
function rowKey(item: OmniboxItem) {
  if (item.type === "bang") return "bang";
  return item.type === "tab" ? `tab-${item.tab.id}` : `suggestion-${item.index}`;
}

// How far the panel dips as it pulses into keyword mode: 1%.
const PULSE_SCALE = 0.99;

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
  const { field, items, value, ready, untouched, onChange, onKeyDown, open, remove, close } = useOmniboxField(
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

  // Every open tab has a row while nothing is typed, and few of them show.
  const list = useRef<HTMLDivElement>(null);
  const rows = useRowsInSight(list, items.length, field.selected, { ...ROWS, above: size.above });

  // Entering a search engine's keyword mode pulses it: a glow of
  // the space's colour (.omnibox-pulse), and a slight dip in scale and
  // back. Both run on the compositor, so the page's work as the mode starts
  // cannot make them stutter: the glow by its layers' opacity, the dip by
  // the `scale` property. Filling a window, it does neither: the glow would
  // spread past the window's edges, and the dip would shrink the window's
  // content inside its frame.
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

  return (
    // Over everything, the page too: a press anywhere else closes it.
    <div
      className="no-drag fixed inset-0 z-40"
      onPointerDown={(event) => event.target === event.currentTarget && close()}
    >
      <div
        ref={panel}
        role="dialog"
        aria-label={target === "current" ? strings.address.omnibox.commandBar : strings.address.omnibox.newTab}
        // Over the window: light or dark as the system is, not the space.
        data-scheme="system"
        data-place={fills ? "window" : undefined}
        style={
          fills
            ? undefined
            : {
                width: `min(${size.width}px, 100vw - 40px)`,
                maxHeight: `min(${size.maxHeight}px, 100vh - 40px)`,
                ...(anchored
                  ? { left: place.left, top: place.top }
                  : { top: `max(20px, 50% - ${size.maxHeight / 2}px)` })
              }
        }
        // Not clipped: the pulse's glow spreads out past its edges. Filling
        // a window, a press that moves on its background moves the window,
        // as its title bar's would; its field, rows and buttons say no-drag.
        className={cn(
          "omnibox palette surface surface-over-page absolute isolate flex flex-col",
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
              <OmniboxIcon item={chosen} glyph="text-palette-typed" />
            ) : (
              <Glyph icon={Search} size={15} weight="medium" className="text-palette-typed" />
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
              "no-drag min-w-0 flex-1 bg-transparent text-palette-typed outline-none select-text selection:bg-palette-text-selection placeholder:text-palette-placeholder",
              anchored ? "text-omnibox-row" : "text-omnibox-large font-medium"
            )}
          />
          {engine && (
            <span className="flex shrink-0 items-center gap-2.25 text-omnibox-row font-medium text-palette-dim">
              {strings.address.omnibox.searchEngine({ engine })}
              <kbd className="grid h-6 place-items-center rounded-control bg-palette-tile px-1.25 font-[inherit] text-palette-arrow">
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
              className="-mr-1.5 bg-palette-tile"
            />
          )}
        </div>

        {items.length > 0 && (
          <>
            {!anchored && <div className="mx-2.5 h-px shrink-0 bg-palette-separator" />}
            <div
              ref={list}
              id="omnibox-list"
              role="listbox"
              className="no-drag min-h-0 flex-1 overflow-y-auto px-2 scrollbar-none"
            >
              <div role="presentation" style={rows.style} className="flex flex-col">
                {items.slice(rows.from, rows.to).map((item, at) => {
                  const index = rows.from + at;
                  return (
                    <OmniboxRow
                      key={rowKey(item)}
                      item={item}
                      index={index}
                      count={items.length}
                      target={target}
                      selected={index === field.selected}
                      onOpen={(how) => open(index, how)}
                      onDelete={() => remove(item)}
                    />
                  );
                })}
              </div>
            </div>
          </>
        )}
      </div>
    </div>
  );
}
