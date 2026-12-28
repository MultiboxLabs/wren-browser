// A row of a list, as a native list's: a tile, a name with a line under it,
// and what it has at its end. The Library's profiles and a download are
// drawn as one. It may hold buttons, so it is no <button> itself, and what
// uses it says what a press does.

import { type HTMLMotionProps, motion } from "motion/react";
import type { ReactNode } from "react";
import { cn } from "@/utils/cn";
import { press } from "@/utils/press";

export function ListRow({
  selected,
  tile,
  title,
  subtitle,
  faint = false,
  trailing,
  className,
  ...props
}: Omit<HTMLMotionProps<"div">, "title" | "children"> & {
  selected: boolean;
  tile: ReactNode;
  title: string;
  subtitle?: ReactNode;
  /** Its text is fainter, as of a file that is gone. */
  faint?: boolean;
  trailing?: ReactNode;
}) {
  return (
    <motion.div
      {...press(0.985)}
      role="button"
      tabIndex={-1}
      className={cn(
        "no-drag group flex h-12.5 shrink-0 items-center gap-3 rounded-row px-1.5",
        selected ? "bg-selected" : "hover:bg-hover",
        className
      )}
      {...props}
    >
      <span className="shrink-0">{tile}</span>
      <span className={cn("flex min-w-0 flex-1 flex-col gap-0.5", faint && "opacity-70")}>
        <span className="truncate">{title}</span>
        {subtitle && <span className="truncate text-subtitle text-fg-2 tabular-nums">{subtitle}</span>}
      </span>
      {trailing}
    </motion.div>
  );
}
