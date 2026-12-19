// Controls for Settings (group.tsx). A choice can open a menu or show
// previews side by side. Push buttons and menu triggers keep their size
// when pressed. Switches use the shared control (ui/switch.tsx).

import { type ComponentProps, type ReactNode, useId } from "react";
import { ChevronsUpDownIcon } from "@/components/icons";
import { Button } from "@/components/ui/button";
import { Menu } from "@/components/ui/menu";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";

/** A choice and the name shown in a menu or under a preview. */
export type SettingOption<Id extends string> = { id: Id; label: string };

/**
 * The choice made, in plain text, beside a small upright pill with a pair
 * of chevrons in it; and a menu of the choices, the one made checked.
 * Pressed, it dims, as the platform's does; it has no hover. `byDefault`:
 * the menu marks that one "(default)"; the button says only the choice.
 */
export function PopUpButton<Id extends string>({
  options,
  chosen,
  byDefault,
  disabled,
  onChoose,
  labelledBy,
  describedBy
}: {
  options: SettingOption<Id>[];
  chosen: Id;
  byDefault?: Id;
  disabled?: boolean;
  onChoose: (id: Id) => void;
  /** The element that names it, by its ID: a row's. */
  labelledBy?: string;
  describedBy?: string;
}) {
  const value = useId();
  return (
    <Menu
      checked={chosen}
      onSelect={onChoose}
      align="end"
      items={options.map(({ id, label }) => ({
        id,
        label: id === byDefault ? strings.settings.choices.byDefault({ choice: label }) : label
      }))}
      trigger={
        <button
          type="button"
          disabled={disabled}
          // Its row's name, then the choice, as VoiceOver says the platform's.
          aria-labelledby={labelledBy ? `${labelledBy} ${value}` : undefined}
          aria-describedby={describedBy}
          className="settings-pop-up no-drag inline-flex h-(--settings-control-height) shrink-0 items-center gap-(--settings-control-gap) outline-none enabled:active:opacity-60 disabled:opacity-45 data-[state=open]:opacity-60"
        >
          <span id={value}>{options.find(({ id }) => id === chosen)?.label}</span>
          <span
            aria-hidden
            className="grid h-(--settings-pop-up-height) w-(--settings-pop-up-width) place-items-center rounded-full bg-(--settings-fill) text-(--settings-label-2) inset-ring inset-ring-(--settings-edge)"
          >
            <ChevronsUpDownIcon />
          </span>
        </button>
      }
    />
  );
}

/** A push button, with a bezel, as a row's action is. */
export function PushButton({ className, ...props }: ComponentProps<typeof Button>) {
  return <Button variant="raised" scale={1} className={cn("settings-control", className)} {...props} />;
}

/** A row of previews. The radio buttons give the row one tab stop and let the arrow keys choose. */
export function PreviewChoices<Id extends string>({
  label,
  options,
  chosen,
  onChoose,
  preview
}: {
  label: string;
  options: SettingOption<Id>[];
  chosen: Id;
  onChoose: (id: Id) => void;
  preview: (id: Id) => ReactNode;
}) {
  const name = useId();
  return (
    <fieldset className="min-w-0 p-(--settings-row-padding)">
      <legend className="float-left mb-(--settings-row-gap) w-full">{label}</legend>
      <div className="clear-both flex gap-(--settings-row-gap)">
        {options.map(({ id, label }) => (
          <label
            key={id}
            className="group/choice relative flex min-w-0 flex-1 flex-col items-center gap-(--settings-control-gap)"
          >
            <input
              type="radio"
              name={name}
              value={id}
              checked={id === chosen}
              onChange={() => onChoose(id)}
              className="peer sr-only"
            />
            <span
              className={cn(
                "w-full rounded-(--settings-preview-radius) brightness-90 grayscale peer-checked:brightness-100 peer-checked:grayscale-0",
                "peer-not-checked:group-hover/choice:brightness-105 group-active/choice:opacity-85",
                "peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-(--accent)",
                "motion-safe:transition-[filter,opacity] motion-safe:duration-(--settings-control-duration) motion-safe:ease-out-strong"
              )}
            >
              {preview(id)}
            </span>
            <span
              className={cn(
                "rounded-full px-(--settings-control-padding) py-0.5 font-medium text-(--settings-label-2)",
                "peer-checked:bg-(--settings-selection) peer-checked:text-(--settings-label) group-hover/choice:text-(--settings-label)",
                "motion-safe:transition-colors motion-safe:duration-(--settings-control-duration) motion-safe:ease-out-strong"
              )}
            >
              {label}
            </span>
          </label>
        ))}
      </div>
    </fieldset>
  );
}
