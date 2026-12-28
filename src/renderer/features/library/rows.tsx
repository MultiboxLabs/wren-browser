// What the Library's lists are made of, beside their rows
// (components/ui/list-row.tsx): the row of an action, and what a list shows
// when it could not be read, or has nothing.

import { motion, useReducedMotion } from "motion/react";
import type { ReactNode } from "react";
import { Button } from "@/components/ui/button/button";
import { Glyph, type Icon as IconType } from "@/components/ui/glyph";
import { cn } from "@/utils/cn";
import { EASE_OUT } from "@/utils/motion";
import { strings } from "@/strings";

/** Whether `query`, already lowercased, is in any of `texts`. */
export const matches = (query: string, ...texts: (string | undefined)[]) =>
  texts.some((text) => text?.toLowerCase().includes(query));

export type ListProps = { query: string; selected: string | null; onSelect: (id: string | null) => void };

export function LoadFailed({ message, onRetry }: { message: string; onRetry: () => void }) {
  return (
    <div role="alert" className="flex flex-col items-center gap-3 pt-10">
      <p className="text-fg-3">{message}</p>
      <Button variant="filled" onClick={onRetry}>
        {strings.common.buttons.tryAgain}
      </Button>
    </div>
  );
}

export function Empty({ children }: { children: ReactNode }) {
  return <p className="pt-10 text-center text-fg-3">{children}</p>;
}

/** Text at a row's end, as a profile's count of spaces. */
export function Trailing({ children }: { children: ReactNode }) {
  return <span className="shrink-0 pr-1.5 text-subtitle text-fg-2 tabular-nums">{children}</span>;
}

export type RowAction = {
  label: string;
  icon: IconType;
  danger?: boolean;
  /** Shown, but it can't be pressed. */
  disabled?: boolean;
  /** At the row's end: its state, for one that is on or off. */
  trailing?: ReactNode;
  onPress: () => void;
};

// A row of the actions: its icon is under the profile's tile, its label under
// the profile's name, and what it trails with under the profile's.
function ActionRow({ label, icon: Icon, danger, disabled, trailing, onPress }: RowAction) {
  return (
    <Button shape="row" onClick={onPress} disabled={disabled} className={cn("h-9 gap-3", danger && "text-danger")}>
      <span className={cn("grid size-9 place-items-center", !danger && "glyph-2")}>
        <Glyph icon={Icon} size={16} />
      </span>
      <span className="min-w-0 flex-1 truncate">{label}</span>
      {trailing && <Trailing>{trailing}</Trailing>}
    </Button>
  );
}

// What can be done to the selected row: rows that slide down from its own,
// pushing the rows under it down. With Reduced Motion they fade. Wrap it in
// `AnimatePresence`, for its exit.
export function RowActions({ actions }: { actions: RowAction[] }) {
  const still = useReducedMotion();
  const ease = { duration: 0.2, ease: EASE_OUT } as const;
  return (
    <motion.div
      initial={{ opacity: 0, ...(still ? {} : { height: 0 }) }}
      animate={{ opacity: 1, ...(still ? {} : { height: "auto" }) }}
      exit={{ opacity: 0, ...(still ? {} : { height: 0 }) }}
      transition={ease}
      className="overflow-hidden"
    >
      <div className="flex flex-col gap-0.5">
        {actions.map((action) => (
          <ActionRow key={action.label} {...action} />
        ))}
      </div>
    </motion.div>
  );
}
