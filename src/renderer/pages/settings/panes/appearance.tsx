// Appearance shows both positions of the address bar, where the layout has a
// sidebar to put it in (features/address/address-bar.ts). Each preview
// (window-preview.tsx) also shows what Window Margins and Auto-Hide Window
// Top Bar do, the second of which shows only where the window has that bar
// (features/window/window-buttons.ts). Match Page Colour is for the address
// bar above the page, so it shows while that is where it is. Favourites per
// Row is how many tiles the sidebar puts across. Window Radius Offset says
// what radius Wren expects, for people to adjust from.

import { PreviewChoices } from "@/pages/settings/controls";
import { ChoiceRow, Group, SliderRow, SwitchRow } from "@/pages/settings/group";
import type { SliderTick } from "@/components/ui/slider/slider";
import type { PaneProps, PaneSetting } from "@/pages/settings/pane";
import { addressBarOptions, favoritesPerRowOptions } from "@/pages/settings/options";
import { DEFAULT_SETTINGS } from "@/stores/settings";
import { addressBarFor } from "@/features/address/address-bar";
import { partsOf } from "@/features/window/layout-mode";
import { buttonsModeFor, canHaveTopBar } from "@/features/window/window-buttons";
import { expectedWindowRadius, MAX_WINDOW_RADIUS_OFFSET } from "@/features/window/window-corner";
import { strings } from "@/strings";
import { WindowPreview } from "./window-preview";

// An offset says which way it goes: +2, 0, -2.
const signed = new Intl.NumberFormat("en", { signDisplay: "exceptZero" });

// How far apart the offset's ticks are. The radius each platform expects is a
// multiple of it, so one is at the default, 0.
const TICK_STEP = 8;

/** The offset's ticks from `min` to `max`, labelled at the ends and the default. */
function offsetTicks(min: number, max: number): SliderTick[] {
  const labels = new Map([
    [min, signed.format(min)],
    [max, signed.format(max)],
    [0, strings.settings.windowRadiusOffset.byDefault]
  ]);
  const ticks: SliderTick[] = [];
  for (let value = min; value <= max; value += TICK_STEP) ticks.push({ value, label: labels.get(value) });
  return ticks;
}

/** Its rows, for the search. */
export const appearanceSettings: PaneSetting[] = [
  { ...strings.settings.favouritesPerRow, options: favoritesPerRowOptions },
  { ...strings.settings.windowMargins, needs: "marginsOptional" },
  { ...strings.settings.autoHideTopBar, needs: "topBar" },
  {
    name: strings.settings.windowRadiusOffset.name,
    about: strings.settings.windowRadiusOffset.about({ radius: "" })
  },
  { name: strings.settings.addressBar.name, options: addressBarOptions, needs: "sidebar" },
  strings.settings.matchPageColour
];

export function AppearancePane({ settings: { values, update } }: PaneProps) {
  const radius = expectedWindowRadius();
  const { sidebar, marginsOptional } = partsOf(values.layoutMode);
  return (
    <Group>
      {/* TODO: show Layout Mode again, here and in `appearanceSettings`, once the stack layout is finished.
      <ChoiceRow
        label={strings.settings.layoutMode.name}
        options={layoutModeOptions}
        chosen={values.layoutMode}
        byDefault={DEFAULT_SETTINGS.layoutMode}
        onChoose={(layoutMode) => update({ layoutMode })}
      /> */}
      {sidebar && (
        <PreviewChoices
          label={strings.settings.addressBar.name}
          options={addressBarOptions}
          chosen={values.addressBar}
          onChoose={(addressBar) => update({ addressBar })}
          preview={(address) => (
            <WindowPreview
              address={address}
              margins={values.windowMargins}
              buttons={buttonsModeFor({
                layout: values.layoutMode,
                autoHide: values.autoHideTopBar,
                addressBar: address,
                margins: values.windowMargins
              })}
            />
          )}
        />
      )}
      {addressBarFor(values.layoutMode, values.addressBar) === "top" && (
        <SwitchRow
          label={strings.settings.matchPageColour.name}
          description={strings.settings.matchPageColour.about}
          checked={values.matchPageColour}
          onChange={(matchPageColour) => update({ matchPageColour })}
        />
      )}
      <ChoiceRow
        label={strings.settings.favouritesPerRow.name}
        description={strings.settings.favouritesPerRow.about}
        options={favoritesPerRowOptions}
        chosen={values.favoritesPerRow}
        byDefault={DEFAULT_SETTINGS.favoritesPerRow}
        onChoose={(favoritesPerRow) => update({ favoritesPerRow })}
      />
      {marginsOptional && (
        <SwitchRow
          label={strings.settings.windowMargins.name}
          description={strings.settings.windowMargins.about}
          checked={values.windowMargins}
          onChange={(windowMargins) => update({ windowMargins })}
        />
      )}
      {canHaveTopBar(values.layoutMode) && (
        <SwitchRow
          label={strings.settings.autoHideTopBar.name}
          description={strings.settings.autoHideTopBar.about}
          checked={values.autoHideTopBar}
          onChange={(autoHideTopBar) => update({ autoHideTopBar })}
        />
      )}
      <SliderRow
        label={strings.settings.windowRadiusOffset.name}
        description={strings.settings.windowRadiusOffset.about({ radius })}
        value={values.windowRadiusOffset}
        min={-radius}
        max={MAX_WINDOW_RADIUS_OFFSET}
        ticks={offsetTicks(-radius, MAX_WINDOW_RADIUS_OFFSET)}
        valueText={(offset) => strings.settings.windowRadiusOffset.value({ offset: signed.format(offset) })}
        onChange={(windowRadiusOffset) => update({ windowRadiusOffset })}
      />
    </Group>
  );
}
