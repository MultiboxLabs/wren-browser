// A checkbox with its label beside it, as a native one: a small rounded
// outline, filled with the space's colour and checked in white while on. The
// whole of it toggles it. Under the pointer, it stands out more: brighter in
// dark, darker in light. What changes is how much of the text's colour shows,
// not the colour: a colour that eased would also ease from light to dark as
// the space's scheme changes, where all else changes at once.

import { Check } from "lucide-react";
import { Checkbox as Radix } from "radix-ui";
import { type ReactNode, useId } from "react";
import { cn } from "@/utils/cn";
import { Glyph } from "./glyph";

export function Checkbox({
  checked,
  onCheckedChange,
  className,
  children
}: {
  checked: boolean;
  onCheckedChange: (checked: boolean) => void;
  className?: string;
  /** Its label. */
  children: ReactNode;
}) {
  const id = useId();
  return (
    <label htmlFor={id} className={cn("group/checkbox no-drag flex w-fit items-center gap-1.5", className)}>
      <Radix.Root
        id={id}
        checked={checked}
        onCheckedChange={(state) => onCheckedChange(state === true)}
        className={cn(
          "relative block size-3.5 shrink-0 rounded-mark",
          checked ? "bg-prominent text-white group-active/checkbox:brightness-90" : "group-active/checkbox:bg-pressed"
        )}
      >
        {!checked && (
          <span className="absolute inset-0 rounded-[inherit] opacity-(--glyph-3) shadow-[inset_0_0_0_1px_var(--fg)] transition-opacity duration-fade group-hover/checkbox:opacity-100" />
        )}
        {/* Positioned out of flow so checking it never shifts the row's baseline. */}
        <Radix.Indicator className="pointer-events-none absolute inset-0 grid place-items-center">
          <Glyph icon={Check} size={10} weight="bold" />
        </Radix.Indicator>
      </Radix.Root>
      <span className="opacity-(--glyph-2) transition-opacity duration-fade group-hover/checkbox:opacity-100">
        {children}
      </span>
    </label>
  );
}
