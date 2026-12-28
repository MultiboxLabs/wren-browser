// A button of the theme picker's: a 32pt square that takes a faint rounded
// fill under the pointer. It is a `Button`, and is drawn on the theme it
// edits, as the picker sets the theme's names for what is in it (palette.ts).

import type { ReactNode } from "react";
import { Button } from "@/components/ui/button/button";
import { cn } from "@/utils/cn";

export function PickerButton({
  label,
  quiet = false,
  disabled,
  onClick,
  className,
  children
}: {
  /** Its tooltip and its name. */
  label: string;
  /** No fill under the pointer, while something else is in hand (a knob being dragged over it). */
  quiet?: boolean;
  disabled?: boolean;
  onClick: () => void;
  className?: string;
  children: ReactNode;
}) {
  return (
    <Button
      shape="square"
      scale={0.9}
      label={label}
      disabled={disabled}
      onClick={onClick}
      className={cn(
        "size-8 rounded-tile transition-[background-color] duration-quick ease-out",
        quiet && "pointer-events-none",
        className
      )}
    >
      {children}
    </Button>
  );
}
