// What onboarding's options have alike, as radio buttons: Choice's cards, and
// the import step's rows.

import { Check } from "lucide-react";
import type { ReactNode } from "react";
import { Glyph } from "@/components/ui/glyph";
import { RadioOption } from "@/components/ui/radio-group";
import { cn } from "@/utils/cn";

/**
 * An option, flat. The one chosen is filled deeper and edged by a line in the
 * text's colour; another lifts only a little under the pointer, half as far
 * as a hover's fill, so one hovered never looks like the one chosen.
 */
export function Option({
  value,
  className,
  children
}: {
  value: string;
  className: string;
  children: (chosen: boolean) => ReactNode;
}) {
  return (
    <RadioOption
      value={value}
      look={(chosen) =>
        cn(
          chosen
            ? "bg-pressed inset-ring-[1.5px] inset-ring-current/45"
            : "bg-fill hover:bg-[color-mix(in_oklab,var(--fill),var(--hover))]",
          className
        )
      }
    >
      {children}
    </RadioOption>
  );
}

/** Its radio circle, with a check on the one chosen. */
export function RadioMark({ chosen, size, className }: { chosen: boolean; size: number; className?: string }) {
  return (
    <span
      style={{ width: size, height: size }}
      className={cn(
        "grid shrink-0 place-items-center rounded-full",
        chosen ? "bg-inverse text-on-inverse" : "border-[1.5px] border-fg-4",
        className
      )}
    >
      {chosen && <Glyph icon={Check} size={Math.round(size * 0.6)} weight="bold" />}
    </span>
  );
}
