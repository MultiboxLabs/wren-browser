// A segmented control: a few names side by side on one track, one of them
// chosen, whose raised thumb slides to the next. For what a view shows, where
// a menu would hide the choices.

import { motion, useReducedMotion } from "motion/react";
import { useId } from "react";
import { cn } from "@/utils/cn";
import { RadioGroup, RadioOption } from "./radio-group";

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
      className={cn("grid h-7 auto-cols-fr grid-flow-col rounded-tile bg-fill p-0.5", className)}
    >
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
          {(chosen) => (
            <>
              {chosen && (
                <motion.span
                  layoutId={thumb}
                  transition={still ? { duration: 0 } : SLIDE}
                  className="absolute inset-0 rounded-control bg-raised shadow-raised"
                />
              )}
              <span className="relative">{option.label}</span>
            </>
          )}
        </RadioOption>
      ))}
    </RadioGroup>
  );
}
