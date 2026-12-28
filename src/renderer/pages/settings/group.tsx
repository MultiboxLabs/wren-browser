// A group of settings, separated by hairlines. Each row has a control at
// its end, or under its name, or opens a page when pressed.

import { ArrowUpRight, ChevronRight, type LucideIcon } from "lucide-react";
import { type ReactNode, useId } from "react";
import { Glyph } from "@/components/ui/glyph";
import { Slider, type SliderTick } from "@/components/ui/slider/slider";
import { Switch } from "@/components/ui/switch/switch";
import { cn } from "@/utils/cn";
import { PopUpButton, type SettingOption } from "./controls";

export function Group({ title, children }: { title?: string; children: ReactNode }) {
  return (
    <section className="flex flex-col gap-(--settings-heading-gap)">
      {title && (
        <h2 className="settings-group-title px-(--settings-row-padding) font-semibold text-(--settings-label-2)">
          {title}
        </h2>
      )}
      <div className="settings-group flex flex-col rounded-(--settings-group-radius)">{children}</div>
    </section>
  );
}

type RowText = {
  label: string;
  /** What it does, under its name. */
  description?: string;
  /** A tile icon (components/icons/tile-icon.tsx) before its name. */
  icon?: ReactNode;
};

/** The IDs of a row's name and description, which name its control for VoiceOver. */
type RowIds = { labelId: string; descriptionId?: string };

function useRowIds(description?: string): RowIds {
  const id = useId();
  return { labelId: `${id}-label`, descriptionId: description ? `${id}-description` : undefined };
}

/** A row with its control at its end, named by the row (`RowIds`). */
export function Row({ label, description, icon, control }: RowText & { control: (ids: RowIds) => ReactNode }) {
  const ids = useRowIds(description);
  return (
    <div className="settings-row">
      {icon && <span className="grid shrink-0">{icon}</span>}
      <RowLabel label={label} description={description} {...ids} />
      <span className="flex shrink-0 items-center gap-(--settings-control-gap)">{control(ids)}</span>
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
        checked === undefined ? (
          <span aria-hidden className="w-(--switch-width)" />
        ) : (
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

/** A number in a range: its name, with what it is now at the row's end, over a slider as wide as the row. */
export function SliderRow({
  value,
  min,
  max,
  ticks,
  valueText,
  onChange,
  label,
  description
}: Omit<RowText, "icon"> & {
  value: number;
  min: number;
  max: number;
  ticks?: SliderTick[];
  /** A value as the row shows it, with its unit. */
  valueText: (value: number) => string;
  onChange: (value: number) => void;
}) {
  const ids = useRowIds(description);
  return (
    <div className="settings-row">
      <div className="flex min-w-0 flex-1 flex-col gap-(--settings-control-gap)">
        <div className="flex gap-(--settings-row-gap)">
          <RowLabel label={label} description={description} {...ids} />
          {/* As wide for every value, so a drag never wraps the description
              again. The slider says it to VoiceOver. */}
          <span aria-hidden className="w-12 shrink-0 text-end text-(--settings-label-2) tabular-nums">
            {valueText(value)}
          </span>
        </div>
        <Slider
          value={value}
          min={min}
          max={max}
          ticks={ticks}
          valueText={valueText}
          onChange={onChange}
          labelledBy={ids.labelId}
          describedBy={ids.descriptionId}
        />
      </div>
    </div>
  );
}

/** A row's name, with its description under it. */
function RowLabel({ label, description, labelId, descriptionId }: Omit<RowText, "icon"> & Partial<RowIds>) {
  return (
    <span className="flex min-w-0 flex-1 flex-col gap-0.5">
      <span id={labelId}>{label}</span>
      {description && (
        <span id={descriptionId} className="settings-caption text-pretty">
          {description}
        </span>
      )}
    </span>
  );
}

type PressRowProps = Omit<RowText, "icon"> & { onOpen: () => void };

/** A whole row that opens a page in a browser tab. */
export function LinkRow(props: PressRowProps) {
  return <PressRow {...props} glyph={ArrowUpRight} />;
}

/** A whole row that opens a page in place of its pane (`Page`), which Back returns from. */
export function PageRow(props: PressRowProps) {
  return <PressRow {...props} glyph={ChevronRight} />;
}

/** A row pressed as a whole, with a glyph at its end that says where it goes. */
function PressRow({ label, description, onOpen, glyph }: PressRowProps & { glyph: LucideIcon }) {
  return (
    <button
      type="button"
      onClick={onOpen}
      className={cn(
        "settings-row no-drag text-start first:rounded-t-(--settings-group-radius) last:rounded-b-(--settings-group-radius)",
        "hover:bg-(--settings-fill) active:bg-(--settings-selection) focus-visible:-outline-offset-2"
      )}
    >
      <RowLabel label={label} description={description} />
      <Glyph icon={glyph} size={15} className="shrink-0 text-(--settings-label-2)" aria-hidden />
    </button>
  );
}

/** A setting with a few choices, in a pop-up button. */
export function ChoiceRow<Id extends string>({
  options,
  chosen,
  byDefault,
  disabled,
  onChoose,
  ...text
}: RowText & {
  options: SettingOption<Id>[];
  chosen: Id;
  byDefault?: Id;
  disabled?: boolean;
  onChoose: (id: Id) => void;
}) {
  return (
    <Row
      {...text}
      control={({ labelId, descriptionId }) => (
        <PopUpButton
          options={options}
          chosen={chosen}
          byDefault={byDefault}
          disabled={disabled}
          onChoose={onChoose}
          labelledBy={labelId}
          describedBy={descriptionId}
        />
      )}
    />
  );
}
