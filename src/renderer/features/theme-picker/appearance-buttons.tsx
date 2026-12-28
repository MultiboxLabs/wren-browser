// The three appearances a theme can have, as a row of buttons over the colour
// pad's top (color-pad.tsx), with their glyphs (appearance-icons.tsx). The
// chosen one sits on a faint rounded square.

import { RadioGroup, RadioOption } from "@/components/ui/radio-group";
import { Tooltip } from "@/components/ui/tooltip/tooltip";
import type { SpaceTheme } from "@/ipc";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { AppearanceIcon } from "./appearance-icons";

const APPEARANCES: { value: SpaceTheme["appearance"]; label: string }[] = [
  { value: "auto", label: strings.pickers.theme.automatic },
  { value: "light", label: strings.pickers.theme.light },
  { value: "dark", label: strings.pickers.theme.dark }
];

export function AppearanceButtons({
  appearance,
  quiet,
  onChange
}: {
  appearance: SpaceTheme["appearance"];
  /** See `PickerButton`. */
  quiet: boolean;
  onChange: (appearance: SpaceTheme["appearance"]) => void;
}) {
  return (
    <RadioGroup
      label={strings.pickers.theme.appearance}
      value={appearance}
      onChange={onChange}
      className="flex h-12 items-center justify-center gap-2"
    >
      {APPEARANCES.map(({ value, label }) => (
        <Tooltip key={value} label={label}>
          <RadioOption
            value={value}
            label={label}
            scale={0.9}
            look={(chosen) =>
              cn(
                "grid size-8 shrink-0 place-items-center rounded-tile transition-[background-color] duration-quick ease-out has-focus-visible:ring-(--picker-foreground)",
                // The chosen glyph is the stronger, as the fill under it says.
                chosen ? "bg-(--picker-hover) text-(--picker-symbol)" : "text-(--picker-glyph)",
                !quiet && "hover:bg-(--picker-hover)"
              )
            }
          >
            {() => <AppearanceIcon appearance={value} />}
          </RadioOption>
        </Tooltip>
      ))}
    </RadioGroup>
  );
}
