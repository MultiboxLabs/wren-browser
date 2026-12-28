// The layout of a step that asks for a choice, in two halves: on the left,
// what the step is and its buttons, which stay as the choice changes; on the
// right, the whole height of the window, what there is to choose from.

import { motion } from "motion/react";
import type { ReactNode } from "react";
import { useAnswerKeys } from "@/hooks/use-answer-keys";
import { Button } from "@/components/ui/button/button";
import { cn } from "@/utils/cn";
import { hasNativeWindowButtons } from "@/utils/platform";
import { strings } from "@/strings";
import { GoButton } from "./go-button";
import { rise } from "./rise";

export function Split({
  title,
  body,
  back,
  backLabel,
  go,
  goLabel,
  canGo = true,
  last,
  finishing,
  panelClassName,
  children
}: {
  title: string;
  body: string;
  back?: () => void;
  /** What the button above the default one says, if not Back. */
  backLabel?: string;
  /** The default button, which Return presses too, while it can be pressed. */
  go: () => void;
  /** What it says, if not what a step's says by whether it is the last. */
  goLabel?: string;
  /** Whether it can be pressed yet: what it goes on with is ready. */
  canGo?: boolean;
  last: boolean;
  finishing: boolean;
  /** For the right half's box. */
  panelClassName?: string;
  children: ReactNode;
}) {
  const ready = canGo && !finishing;
  useAnswerKeys(() => ready && go(), back);
  return (
    <div className="flex h-full">
      <div className="flex w-88 shrink-0 flex-col px-11 pt-20 pb-10">
        <motion.h1
          {...rise(0)}
          className="text-onboarding-title leading-tight font-bold tracking-[-0.02em] text-balance"
        >
          {title}
        </motion.h1>
        <motion.p {...rise(1)} className="mt-3 text-onboarding-body leading-relaxed text-pretty text-fg-2">
          {body}
        </motion.p>
        <motion.div {...rise(2)} className="mt-auto flex flex-col gap-2">
          {back && (
            <Button shape="large" className="w-full font-medium" onClick={back}>
              {backLabel ?? strings.common.buttons.back}
            </Button>
          )}
          <GoButton className="w-full" disabled={!ready} onClick={go}>
            {goLabel ?? (last ? strings.onboarding.steps.startBrowsing : strings.common.buttons.continue)}
          </GoButton>
        </motion.div>
      </div>
      {/* Divided from the left by a line as the window's own edge is drawn.
          It runs on past the window's right edge, farther than a step slides
          (`SLIDE`, onboarding.tsx), so a step sliding in or out never shows
          the window bare beside it; its padding keeps what is in it where it
          would be. On platforms that draw window controls in the page, leave
          room at the top so scrolling lists and the icon picker stay clear of
          them. */}
      <motion.div
        {...rise(1)}
        className={cn(
          "no-drag -mr-8 flex min-w-0 flex-1 flex-col justify-center border-l border-(--onboarding-divider) bg-fill pr-20 pl-12",
          !hasNativeWindowButtons() && "pt-10",
          panelClassName
        )}
      >
        {children}
      </motion.div>
    </div>
  );
}
