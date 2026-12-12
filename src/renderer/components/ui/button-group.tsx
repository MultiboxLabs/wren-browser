// A row of buttons (button.tsx) that share a background. Put a
// ButtonGroupSeparator between any two that need a dividing line.

import { type ComponentProps, createContext } from "react";
import { cn } from "@/utils/cn";

/** Buttons in a glass group scale together on press (button.tsx). */
export const InGlassGroup = createContext(false);

export function ButtonGroup({
  variant = "plain",
  className,
  children,
  ...props
}: ComponentProps<"div"> & { variant?: "plain" | "glass" }) {
  const glass = variant === "glass";
  return (
    <InGlassGroup value={glass}>
      <div
        role="group"
        className={cn(
          "inline-flex shrink-0 items-center",
          glass && "button-group-glass no-drag relative isolate rounded-full px-1 py-0.75",
          className
        )}
        {...props}
      >
        {glass ? (
          <>
            <span aria-hidden className="glass pointer-events-none absolute -z-1 rounded-full" />
            <div className="button-group-content flex items-center gap-[inherit] [&>button]:min-h-7.5 [&>button]:min-w-7.5 [&>button]:rounded-full">
              {children}
            </div>
          </>
        ) : (
          children
        )}
      </div>
    </InGlassGroup>
  );
}

/** A line that disappears while either neighbour highlights (button-group.css). */
export function ButtonGroupSeparator() {
  return (
    <span aria-hidden className="button-group-separator grid w-1.25 shrink-0 place-items-center">
      <span className="h-4 w-px bg-separator" />
    </span>
  );
}
