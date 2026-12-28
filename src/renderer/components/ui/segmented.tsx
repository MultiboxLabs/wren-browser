// A segmented control: a few names side by side on one track, one of them
// chosen, whose raised thumb slides to the next. For what a view shows, where
// a menu would hide the choices.

import { motion, useReducedMotion } from "motion/react";
import { useId } from "react";
import { cn } from "@/utils/cn";
import { RadioGroup, RadioOption } from "./radio-group";

// Columns as wide as each other, for the names and for the thumb under them.
const COLUMNS = "grid auto-cols-fr grid-flow-col";

const SLIDE = { type: "spring", duration: 0.3, bounce: 0.15 } as const;

export function Segmented<Value extends string>({
  label,
  options,
  value,
  onChange,
  className
}: {
  /** What is chosen, for assistive technology. */
  label: string;
  options: { value: Value; label: string }[];
  value: Value;
  onChange: (value: Value) => void;
  className?: string;
}) {
  const thumb = useId();
  const still = useReducedMotion();
  return (
    <RadioGroup
      label={label}
      value={value}
      onChange={onChange}
      className={cn("relative h-7 rounded-tile bg-fill p-0.5", COLUMNS, className)}
    >
      {/* The thumb, under every name, so none is hidden as it slides past:
          in an option of its own, it would cover those before it. */}
      <span aria-hidden className={cn("pointer-events-none absolute inset-0.5", COLUMNS)}>
        {options.map((option) => (
          <span key={option.value} className="grid">
            {option.value === value && (
              <motion.span
                layoutId={thumb}
                transition={still ? { duration: 0 } : SLIDE}
                className="rounded-control bg-raised shadow-raised"
              />
            )}
          </span>
        ))}
      </span>
      {options.map((option) => (
        <RadioOption
          key={option.value}
          value={option.value}
          // The thumb moves, and nothing else does.
          scale={1}
          look={(chosen) =>
            cn(
              "grid place-items-center rounded-control px-2.5 text-subtitle font-medium",
              chosen ? "text-fg" : "text-fg-2 hover:text-fg"
            )
          }
        >
          {() => option.label}
        </RadioOption>
      ))}
    </RadioGroup>
  );
}
