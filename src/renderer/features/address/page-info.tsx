// The page info button, and the popover it opens (page-info-content.tsx).
// While the page asks for permissions, the popover is the prompt for them
// instead (permission-prompt.tsx). What it shows is Chromium's, for the
// active tab; every change goes back to it. The button is in the address
// field, atop the sidebar or the page, and in a Mini Wren's toolbar
// (features/mini-wren/toolbar.tsx), where the popover has what a Mini Wren has.

import { AnimatePresence, motion, useReducedMotion } from "motion/react";
import { useRef, useState } from "react";
import { PageInfoIcon } from "@/components/icons/icons";
import { Button } from "@/components/ui/button/button";
import { Popover } from "@/components/ui/popover/popover";
import { type BrowserTab, permission, type PermissionPrompt } from "@/ipc";
import { usePermissionPrompt, useShowing } from "@/stores/page";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { logFailure } from "@/utils/log";
import { EASE_LEAVE, scaleTo } from "@/utils/motion";
import { Anchor } from "./anchor";
import { PageInfo } from "./page-info-content";
import { PermissionPromptContent } from "./permission-prompt";

/**
 * The page info button, which the site's bubbles hang off (its mark is
 * "page-info") while it is `marked`, and which opens the popover.
 * `miniWren`: in a Mini Wren's toolbar, its popover has what a Mini Wren
 * has. `className` and `iconSize`: the button's own.
 */
export function PageInfoButton({
  tab,
  miniWren = false,
  marked = true,
  className,
  iconSize = 18
}: {
  tab?: BrowserTab;
  miniWren?: boolean;
  /** It carries the mark: false for a copy of it the bubbles don't hang off. */
  marked?: boolean;
  className?: string;
  iconSize?: number;
}) {
  // A button is pressed while what it opens is open: the popover, or one
  // of Chromium's bubbles hanging off its mark.
  const showing = useShowing();
  const [open, setOpen] = useState(false);
  // A bubble of Chromium's that opens below the button closes the popover.
  const anchored = marked && showing.includes("page-info");
  if (anchored && open) setOpen(false);
  // The page's request for permissions, which the popover shows in place of
  // page info while it is open. It stays on a press elsewhere, or as the
  // window goes out of use, for want of anything else to bring it back.
  // Escape and a press on the button close it with no answer, as a press
  // closes Chromium's bubble. A quiet request is only a dot on the button,
  // and a press asks for its full prompt.
  const shown = usePermissionPrompt();
  const prompt = marked ? shown : null;
  const asking = prompt !== null && !prompt.quiet;
  const quiet = prompt !== null && prompt.quiet;
  if (asking && open) setOpen(false);
  // The prompt the popover last showed, which it keeps as it goes, so it
  // fades out as the prompt and not as page info. Page info opened puts it
  // back.
  const [last, setLast] = useState<PermissionPrompt | null>(null);
  if (asking && prompt !== last) setLast(prompt);
  if (open && last) setLast(null);
  const promptShown = asking ? prompt : open ? null : last;
  // A press on the button while Chromium's bubble is open closes the bubble
  // (Wren does), and must not open the popover in its place, though the
  // bubble is gone by the time of the click.
  const pressedAnchored = useRef(false);
  return (
    <Anchor name={marked ? "page-info" : null}>
      <Popover
        open={asking || open}
        onOpenChange={(next) => {
          if (asking) {
            if (!next) permission.answer(prompt.id, "dismiss").catch(logFailure);
          } else if (quiet && next) {
            permission.showFull(prompt.id).catch(logFailure);
          } else {
            setOpen(next && !pressedAnchored.current);
          }
        }}
        label={promptShown ? promptShown.title : strings.pageInfo.popover.title}
        stayOnOutsidePress={asking}
        stayOnWindowBlur={asking}
        trigger={
          <Button
            icon={PageInfoIcon}
            iconSize={iconSize}
            label={quiet ? strings.pageInfo.popover.showPermissionRequest : strings.pageInfo.popover.title}
            shape="square"
            className={cn("relative", className)}
            pressed={anchored}
            onPointerDown={() => (pressedAnchored.current = anchored)}
            onKeyDown={() => (pressedAnchored.current = anchored)}
          >
            <AnimatePresence>{quiet && <QuietDot />}</AnimatePresence>
          </Button>
        }
      >
        {promptShown ? (
          <PermissionPromptContent prompt={promptShown} />
        ) : (
          <PageInfo tab={tab} miniWren={miniWren} onClose={() => setOpen(false)} />
        )}
      </Popover>
    </Anchor>
  );
}

// A quiet request's dot. It pops in, small at first and a little past its
// size, so a glance elsewhere catches it, and fades as it goes: when the
// request ends, or a press opens its full prompt. With Reduced Motion it
// only fades.
function QuietDot() {
  const still = useReducedMotion();
  return (
    <motion.span
      aria-hidden
      initial={{ opacity: 0, ...scaleTo(still, 0.4) }}
      animate={{ opacity: 1, ...scaleTo(still, 1) }}
      exit={{ opacity: 0, ...scaleTo(still, 0.6), transition: { duration: 0.12, ease: EASE_LEAVE } }}
      transition={{ scale: DOT_ARRIVE, opacity: { duration: 0.1, ease: "easeOut" } }}
      className="absolute top-1 right-1 size-1.5 rounded-full bg-prominent"
    />
  );
}

const DOT_ARRIVE = { type: "spring", duration: 0.35, bounce: 0.3 } as const;
