// The options of a `RadioGroup` drawn with a radio circle, for a choice that
// a page asks for: `OptionCard`, with room to say what it means, and
// `OptionRow`, one of a list.

import { Check } from "lucide-react";
import type { ReactNode } from "react";
import { cn } from "@/utils/cn";
import { Glyph } from "./glyph";
import { RadioOption } from "./radio-group";

/** An icon, and a title over a sentence or two. */
export function OptionCard({
  icon,
  title,
  note,
  body,
  value
}: {
  icon: ReactNode;
  title: string;
  /** A word beside the title: "Recommended". */
  note?: string;
  body: string;
  /** What choosing it chooses, in its `RadioGroup`. */
  value: string;
}) {
  return (
    <Option value={value} className="flex w-full items-start gap-4.5 rounded-surface-large px-5.5 py-5.5">
      {(chosen) => (
        <>
          <span className="mt-0.5">{icon}</span>
          <span className="flex min-w-0 flex-1 flex-col gap-1.5">
            <span className="flex items-baseline gap-2">
              <span className="text-page-heading font-semibold tracking-[-0.01em]">{title}</span>
              {note && <span className="text-subtitle font-medium text-fg-3">{note}</span>}
            </span>
            <span className="text-page-detail leading-relaxed text-pretty text-fg-2">{body}</span>
          </span>
          <RadioMark chosen={chosen} size={22} className="mt-0.5" />
        </>
      )}
    </Option>
  );
}

/** An icon and a name, with a line under it. */
export function OptionRow({
  icon,
  name,
  detail,
  value,
  className
}: {
  icon: ReactNode;
  className?: string;
  name: string;
  detail?: string;
  /** What choosing it chooses, in its `RadioGroup`. */
  value: string;
}) {
  return (
    <Option value={value} className={cn("flex h-14 shrink-0 items-center gap-3.5 rounded-surface px-3.5", className)}>
      {(chosen) => (
        <>
          {icon}
          <span className="flex min-w-0 flex-1 flex-col">
            <span className="truncate text-page-body font-medium">{name}</span>
            {detail && <span className="text-subtitle text-fg-3">{detail}</span>}
          </span>
          <RadioMark chosen={chosen} size={20} />
        </>
      )}
    </Option>
  );
}

// An option, flat. The one chosen is filled deeper and edged by a line in the
// text's colour; another lifts only a little under the pointer, half as far
// as a hover's fill, so one hovered never looks like the one chosen.
function Option({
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

// Its radio circle, with a check on the one chosen.
function RadioMark({ chosen, size, className }: { chosen: boolean; size: number; className?: string }) {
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
