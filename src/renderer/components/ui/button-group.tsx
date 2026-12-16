// A row of buttons (button.tsx) that share a background. Put a
// ButtonGroupSeparator between any two that need a dividing line. A glass
// group can also hold one button alone (`single`), as a round glass button
// of the navigation group's height that is pressed as it is.

import { type ComponentProps, createContext } from "react";
import { cn } from "@/utils/cn";

/** Buttons in a glass group scale together on press (button.tsx). */
export const InGlassGroup = createContext(false);

/**
 * The classes that draw a glass group and its press (button-group.css),
 * for a box that holds its glass and its `button-group-content`:
 * ButtonGroup's, or one drawn as a group, such as a title bar's search,
 * which is a `single` one while closed.
 */
export const glassGroup = ({ single }: { single: boolean }) =>
  cn("button-group-glass", single && "button-group-single");

export function ButtonGroup({
  variant = "plain",
  single = false,
  className,
  children,
  ...props
}: ComponentProps<"div"> & {
  variant?: "plain" | "glass";
  /**
   * A glass group of one button, whose glass is the button: it fills the
   * glass, rim and all, and the whole glass lights up under the pointer, in
   * place of a circle round the glyph.
   */
  single?: boolean;
}) {
  const glass = variant === "glass";
  return (
    <InGlassGroup value={glass}>
      <div
        role="group"
        className={cn(
          "inline-flex shrink-0 items-center",
          glass && [glassGroup({ single }), "no-drag relative isolate rounded-full", !single && "px-1 py-0.75"],
          className
        )}
        {...props}
      >
        {glass ? (
          <>
            <span aria-hidden className="glass pointer-events-none absolute -z-1 rounded-full" />
            {/* Its buttons are 30px, with 3px of glass round them, 36px in
                all, which a single one fills. */}
            <div
              className={cn(
                "button-group-content flex items-center gap-[inherit] [&>button]:rounded-full",
                single ? "[&>button]:min-h-9 [&>button]:min-w-9" : "[&>button]:min-h-7.5 [&>button]:min-w-7.5"
              )}
            >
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
