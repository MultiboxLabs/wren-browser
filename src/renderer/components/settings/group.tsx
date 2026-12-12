// A group of settings, separated by hairlines. Each row has a control at
// its end or opens a page when pressed.

import { ArrowUpRight } from "lucide-react";
import { type ReactNode, useId } from "react";
import { Glyph } from "@/components/ui/glyph";
import { Switch } from "@/components/ui/switch";
import { cn } from "@/utils/cn";
import { PopUpButton, type SettingOption } from "./controls";

export function Group({ title, children }: { title?: string; children: ReactNode }) {
  return (
    <section className="flex flex-col gap-1.5">
      {title && <h2 className="px-(--settings-row-padding) font-semibold">{title}</h2>}
      <div className="flex flex-col rounded-(--settings-group-radius) bg-(--settings-group) inset-ring inset-ring-(--settings-edge)">
        {children}
      </div>
    </section>
  );
}

type RowText = {
  label: string;
  /** What it does, under its name. */
  description?: string;
  /** A tile icon (components/tile-icon.tsx) before its name. */
  icon?: ReactNode;
};

/** The IDs of a row's name and description, which name its control for VoiceOver. */
type RowIds = { labelId: string; descriptionId?: string };

/** A row with its control at its end, named by the row (`RowIds`). */
export function Row({ label, description, icon, control }: RowText & { control: (ids: RowIds) => ReactNode }) {
  const id = useId();
  const labelId = `${id}-label`;
  const descriptionId = description ? `${id}-description` : undefined;
  return (
    <div className={rowClass}>
      {icon && <span className="grid shrink-0">{icon}</span>}
      <span className="flex min-w-0 flex-1 flex-col gap-0.5">
        <span id={labelId}>{label}</span>
        {description && (
          <span
            id={descriptionId}
            className="text-(length:--settings-text-small) leading-4 text-pretty text-(--settings-label-2)"
          >
            {description}
          </span>
        )}
      </span>
      <span className="flex shrink-0 items-center gap-2">{control({ labelId, descriptionId })}</span>
    </div>
  );
}

/** Leave room for the switch while its value is still loading. */
export function SwitchRow({
  checked,
  disabled,
  onChange,
  ...text
}: RowText & { checked: boolean | undefined; disabled?: boolean; onChange: (checked: boolean) => void }) {
  return (
    <Row
      {...text}
      control={({ labelId, descriptionId }) =>
        checked !== undefined && (
          <Switch
            checked={checked}
            disabled={disabled}
            onCheckedChange={onChange}
            labelledBy={labelId}
            describedBy={descriptionId}
          />
        )
      }
    />
  );
}

/** A whole row that opens a page in a browser tab. */
export function LinkRow({ label, onOpen }: { label: string; onOpen: () => void }) {
  return (
    <button
      type="button"
      onClick={onOpen}
      className={cn(
        rowClass,
        "no-drag justify-between first:rounded-t-(--settings-group-radius) last:rounded-b-(--settings-group-radius)",
        "hover:bg-(--settings-fill) active:bg-(--settings-selection) focus-visible:-outline-offset-2"
      )}
    >
      {label}
      <Glyph icon={ArrowUpRight} size={15} className="text-(--settings-label-2)" aria-hidden />
    </button>
  );
}

/** A setting with a few choices, in a pop-up button. */
export function ChoiceRow<Id extends string>({
  options,
  chosen,
  byDefault,
  onChoose,
  ...text
}: RowText & { options: SettingOption<Id>[]; chosen: Id; byDefault?: Id; onChoose: (id: Id) => void }) {
  return (
    <Row
      {...text}
      control={({ labelId, descriptionId }) => (
        <PopUpButton
          options={options}
          chosen={chosen}
          byDefault={byDefault}
          onChoose={onChoose}
          labelledBy={labelId}
          describedBy={descriptionId}
        />
      )}
    />
  );
}

// The separator belongs to the lower row, so the first row needs none.
const rowClass = cn(
  "relative flex min-h-(--settings-row-height) items-center gap-(--settings-row-gap) px-(--settings-row-padding) py-3",
  "not-first:before:absolute not-first:before:inset-x-px not-first:before:top-0 not-first:before:h-px not-first:before:bg-(--settings-edge)"
);
