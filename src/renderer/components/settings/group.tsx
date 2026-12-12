// A pane's settings, as the platform's grouped forms lay them out: groups
// of rows in rounded boxes, a title above a group and a note below it if it
// needs one, and a hairline between each pair of rows.
// A row says what it sets, with what it does under it, and has its control
// at its end; or the whole row is a button that goes somewhere (`LinkRow`).

import { ArrowUpRight, ChevronRight } from "lucide-react";
import { type ReactNode, useId } from "react";
import { Glyph } from "@/components/ui/glyph";
import { Switch } from "@/components/ui/switch";
import { cn } from "@/utils/cn";
import { PopUpButton, type SettingOption } from "./controls";

/** Rows that go together, with a title above them and a note below them, if they need either. */
export function Group({ title, footer, children }: { title?: string; footer?: string; children: ReactNode }) {
  return (
    <section className="flex flex-col gap-1.5">
      {title && <h2 className="px-(--settings-row-padding) font-semibold">{title}</h2>}
      <div className="flex flex-col rounded-(--settings-group-radius) bg-(--settings-group) shadow-[inset_0_0_0_0.5px_var(--settings-edge)]">
        {children}
      </div>
      {footer && (
        <p className="px-(--settings-row-padding) text-(length:--settings-text-small) leading-4 text-pretty text-(--settings-label-2)">
          {footer}
        </p>
      )}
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
export function Row({ control, ...text }: RowText & { control: (ids: RowIds) => ReactNode }) {
  const ids = useRowIds(text.description);
  return (
    <div className={rowClass}>
      <RowLabel {...text} ids={ids} />
      <span className="flex shrink-0 items-center gap-2">{control(ids)}</span>
    </div>
  );
}

/** A setting that is on or off. */
export function SwitchRow({
  checked,
  onChange,
  ...text
}: RowText & { checked: boolean; onChange: (checked: boolean) => void }) {
  return (
    <Row
      {...text}
      control={({ labelId, descriptionId }) => (
        <Switch checked={checked} onCheckedChange={onChange} labelledBy={labelId} describedBy={descriptionId} />
      )}
    />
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

/**
 * A row that goes somewhere as it is pressed: to a pane of its own, marked
 * with a chevron, or out of the window, such as to a tab, marked with an
 * arrow out.
 */
export function LinkRow({ to, onPress, ...text }: RowText & { to: "pane" | "outside"; onPress: () => void }) {
  const ids = useRowIds(text.description);
  return (
    <button
      type="button"
      onClick={onPress}
      aria-labelledby={ids.labelId}
      aria-describedby={ids.descriptionId}
      className={cn(
        rowClass,
        "text-left first:rounded-t-(--settings-group-radius) last:rounded-b-(--settings-group-radius) hover:bg-(--settings-fill) active:bg-(--settings-selection)"
      )}
    >
      <RowLabel {...text} ids={ids} />
      <span className="grid shrink-0 glyph-3">
        <Glyph icon={to === "pane" ? ChevronRight : ArrowUpRight} size={14} />
      </span>
    </button>
  );
}

// The IDs of a row's name, and of its description if it has one.
function useRowIds(description: string | undefined): RowIds {
  const id = useId();
  return { labelId: `${id}-label`, descriptionId: description ? `${id}-description` : undefined };
}

// The separator belongs to the lower row, so the first row needs none.
const rowClass = cn(
  "relative flex min-h-(--settings-row-height) items-center gap-(--settings-row-gap) px-(--settings-row-padding) py-3",
  "not-first:before:absolute not-first:before:inset-x-(--settings-row-padding) not-first:before:top-0 not-first:before:h-[0.5px] not-first:before:bg-(--settings-separator)"
);

// A row's icon, its name, and what it does under it.
function RowLabel({ label, description, icon, ids }: RowText & { ids: RowIds }) {
  return (
    <>
      {icon && <span className="grid shrink-0">{icon}</span>}
      <span className="flex min-w-0 flex-1 flex-col gap-0.5">
        <span id={ids.labelId}>{label}</span>
        {description && (
          <span
            id={ids.descriptionId}
            className="text-(length:--settings-text-small) leading-4 text-pretty text-(--settings-label-2)"
          >
            {description}
          </span>
        )}
      </span>
    </>
  );
}
