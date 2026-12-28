// A choice of one among a few, each drawn as what uses it likes: a card, a
// row, a pill, a glyph. Under each is the platform's own radio button, unseen,
// so the group is one stop for Tab, the arrow keys choose, and Return is left
// to what it answers, such as a step's default button, which Radix's radio
// buttons would keep.

import { motion } from "motion/react";
import { createContext, type ReactNode, useContext, useId } from "react";
import { cn } from "@/utils/cn";
import { press } from "@/utils/press";

type Group = { name: string; value: string | undefined; choose: (value: string) => void };

const GroupContext = createContext<Group | null>(null);

export function RadioGroup<Value extends string>({
  label,
  value,
  onChange,
  className,
  children
}: {
  /** What is chosen, for assistive technology. */
  label: string;
  /** The option chosen, if one is. */
  value: Value | undefined;
  onChange: (value: Value) => void;
  className?: string;
  children: ReactNode;
}) {
  const name = useId();
  return (
    // Only its own options choose, which are given its values.
    <GroupContext value={{ name, value, choose: (chosen) => onChange(chosen as Value) }}>
      <div role="radiogroup" aria-label={label} className={className}>
        {children}
      </div>
    </GroupContext>
  );
}

/**
 * An option, in a `RadioGroup`. What it holds names it, unless `label` does.
 * It shows the keyboard's focus as a ring round its box.
 */
export function RadioOption({
  value,
  label,
  scale = 0.985,
  look,
  children,
  ...props
}: {
  value: string;
  label?: string;
  /** How far it scales while pressed (utils/press.ts). */
  scale?: number;
  /** Its box's classes. Not `className`, which a Tooltip round it would join to its own as text. */
  look?: (chosen: boolean) => string;
  children: (chosen: boolean) => ReactNode;
}) {
  const group = useContext(GroupContext);
  if (!group) throw new Error("A RadioOption needs a RadioGroup round it.");
  const chosen = group.value === value;
  return (
    <motion.label
      {...props}
      {...press(scale)}
      className={cn("no-drag relative has-focus-visible:ring-2 has-focus-visible:ring-accent/45", look?.(chosen))}
    >
      <input
        type="radio"
        name={group.name}
        value={value}
        checked={chosen}
        onChange={() => group.choose(value)}
        aria-label={label}
        className="sr-only"
      />
      {children(chosen)}
    </motion.label>
  );
}
