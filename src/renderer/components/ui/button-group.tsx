// A row of buttons (button.tsx) that share a background. Put a
// ButtonGroupSeparator between any two that need a dividing line.

import { type ComponentProps, createContext } from "react";
import { cn } from "@/utils/cn";

/** Buttons in a glass group scale together on press (button.tsx). */
export const InGlassGroup = createContext(false);

/**
 * The classes that draw a glass group and its press (button-group.css),
 * for a box that holds its glass and its `button-group-content`:
 * ButtonGroup's, or one drawn as a group, such as a title bar's search.
 */
export const glassGroup = (hoverFill: boolean) => cn("button-group-glass", hoverFill && "button-group-hover-fill");

export function ButtonGroup({
  variant = "plain",
  hoverFill = false,
  className,
  children,
  ...props
}: ComponentProps<"div"> & {
  variant?: "plain" | "glass";
  /**
   * Under the pointer, a glass group's whole glass lights up, not a circle
   * round the glyph: for a group of one button, whose glass is the button.
   */
  hoverFill?: boolean;
}) {
  const glass = variant === "glass";
  return (
    <InGlassGroup value={glass}>
      <div
        role="group"
        className={cn(
          "inline-flex shrink-0 items-center",
          glass && [glassGroup(hoverFill), "no-drag relative isolate rounded-full px-1 py-0.75"],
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
