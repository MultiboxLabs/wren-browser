// The find bar, at the active page's top right, in the page's own box, so
// under its address bar if it has one (address/page-bar.tsx): the string to
// look for, how many matches it has and which is current, and the buttons
// to step through them and to end the find. Chromium finds (`find`, ipc/client.ts)
// and decides when one opens, by ⌘F or Find Next, and when it ends; Return
// steps, Shift-Return steps back, Control-Return or Command-Return (Ctrl-Enter
// elsewhere) clicks the current match, and Escape ends it. It slides down out
// of the page's top edge as a find opens, and back up into it as it ends.

import { ChevronDown, ChevronUp, X } from "lucide-react";
import { AnimatePresence, motion, useIsPresent, useReducedMotion } from "motion/react";
import { type KeyboardEvent, useEffect, useRef, useState } from "react";
import { Button } from "@/components/ui/button/button";
import { find } from "@/ipc";
import { type FindState, useFind } from "@/stores/find";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { EASE_OUT_QUAD } from "@/utils/motion";
import { modifiersOf } from "@/utils/shortcut";

// It slides solid, never fading, in 120ms each way, as Chromium's own find
// bar does. Hidden, it is wholly above the page's top edge, its shadow too.
// With Reduced Motion, it comes and goes at once.
const HIDDEN = { y: "-100%" };
const SHOWN = { y: 0 };
const SLIDE = { y: { duration: 0.12, ease: EASE_OUT_QUAD } } as const;

/**
 * The bar of the find open on `tab`, if one is: with that tab alone, as
 * Chrome's is. In the box of the tab's page, whose corners it takes.
 */
export function FindBar({ tab }: { tab: number }) {
  const open = useFind();
  return <AnimatePresence>{open?.request?.tab === tab && <FindField key="find" find={open} />}</AnimatePresence>;
}

function FindField({ find: { bar, request, claim } }: { find: FindState }) {
  const input = useRef<HTMLInputElement>(null);
  const still = useReducedMotion();
  // While it goes, the keyboard and the pointer are the page's.
  const present = useIsPresent();
  // What the field holds: what the user types, ahead of Chromium's word on
  // it, and what a find opening has, which may be a selection in the page.
  // The field takes the keyboard only when the opening asks it to: a find
  // that opens by itself, as a tab with one comes back, leaves it where it is.
  const [text, setText] = useState(bar.query);
  useEffect(() => {
    if (!request || !claim()) return;
    setText(request.query);
    if (!request.focus) return;
    input.current?.focus();
    input.current?.select();
  }, [request?.key]);

  const matches = bar.count > 0;
  // Nothing is said of a string that is empty, or has no result yet.
  const tally = text && bar.count >= 0 ? strings.address.find.tally({ active: bar.active, count: bar.count }) : "";

  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.nativeEvent.isComposing) return;
    if (event.key === "Enter") {
      event.preventDefault();
      if (event.ctrlKey || modifiersOf(event).primary) find.end(true);
      else if (matches) find.step(event.shiftKey);
    } else if (event.key === "Escape") {
      event.preventDefault();
      find.end(false);
    }
  };

  return (
    // The page's edges, which clip it as it slides. The page takes the
    // pointer everywhere but on the bar.
    <div className="pointer-events-none absolute inset-0 overflow-hidden rounded-[inherit]">
      {/* What slides: the bar, the gap of 2.5 above it, and its shadow's
          reach below it, so that sliding it by its own height hides it. */}
      <motion.div
        inert={!present}
        // A find that opens without the keyboard is one coming back with
        // its tab (`FindShown`). It was open all along, so it is there at once.
        initial={still || !request?.focus ? false : HIDDEN}
        animate={{ ...SHOWN, transition: SLIDE }}
        exit={still ? undefined : { ...HIDDEN, transition: SLIDE }}
        className="absolute top-0 right-2.5 pt-2.5 pb-surface-shadow-small"
      >
        <div
          role="search"
          // Over the page: light or dark as the system is, not the space.
          data-scheme="system"
          className={cn(
            "find-bar palette surface surface-over-page surface-shadow-small no-drag flex h-10 w-75 items-center gap-0.5 pr-1.5 pl-3.5",
            present && "pointer-events-auto"
          )}
        >
          <input
            ref={input}
            value={text}
            onChange={(event) => {
              setText(event.target.value);
              find.set(event.target.value);
            }}
            onKeyDown={onKeyDown}
            aria-label={strings.address.find.label}
            spellCheck={false}
            autoCapitalize="off"
            autoCorrect="off"
            className="mr-1.5 min-w-0 flex-1 bg-transparent text-omnibox-row font-semibold text-palette-typed outline-none select-text selection:bg-palette-text-selection"
          />
          <span aria-live="polite" className="mr-1 text-caption text-palette-dim tabular-nums">
            {tally}
          </span>
          {/* Their corners run beside the bar's, 6px in from its edge. */}
          <Button
            icon={ChevronUp}
            label={strings.address.find.previous}
            disabled={!matches}
            onClick={() => find.step(true)}
            className="rounded-surface-control"
          />
          <Button
            icon={ChevronDown}
            label={strings.address.find.next}
            disabled={!matches}
            onClick={() => find.step(false)}
            className="rounded-surface-control"
          />
          <Button
            icon={X}
            label={strings.common.buttons.close}
            onClick={() => find.end(false)}
            className="rounded-surface-control"
          />
        </div>
      </motion.div>
    </div>
  );
}
