// Appearance shows both positions of the address bar. Each preview
// (window-preview.tsx) also shows what Window Margins and Auto-Hide Window Top
// Bar do, the second of which shows only where Wren draws that bar, as on
// Windows. Match Page Colour is for the address bar above the page, so it
// shows with that chosen. Favourites per Row is how many tiles the sidebar
// puts across. Window Radius Offset says what radius Wren expects, for people
// to adjust from.

import { PreviewChoices } from "@/components/settings/controls";
import { ChoiceRow, Group, SliderRow, SwitchRow } from "@/components/settings/group";
import type { SliderTick } from "@/components/ui/slider";
import type { PaneProps } from "@/pages/settings/pane";
import { addressBarOptions, DEFAULT_FAVORITES_PER_ROW, favoritesPerRowOptions } from "@/state/settings";
import { expectedWindowRadius, MAX_WINDOW_RADIUS_OFFSET } from "@/state/window-corner";
import { strings } from "@/strings";
import { hasNativeWindowButtons } from "@/utils/platform";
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

export function AppearancePane({ settings: { values, update } }: PaneProps) {
  const radius = expectedWindowRadius();
  return (
    <Group>
      <PreviewChoices
        label={strings.settings.addressBar.name}
        options={addressBarOptions}
        chosen={values.addressBar}
        onChoose={(addressBar) => update({ addressBar })}
        preview={(address) => (
          <WindowPreview address={address} margins={values.windowMargins} topBar={!values.windowsAutoHideTopbar} />
        )}
      />
      {values.addressBar === "top" && (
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
        byDefault={DEFAULT_FAVORITES_PER_ROW}
        onChoose={(favoritesPerRow) => update({ favoritesPerRow })}
      />
      <SwitchRow
        label={strings.settings.windowMargins.name}
        description={strings.settings.windowMargins.about}
        checked={values.windowMargins}
        onChange={(windowMargins) => update({ windowMargins })}
      />
      {!hasNativeWindowButtons() && (
        <SwitchRow
          label={strings.settings.windowsAutoHideTopbar.name}
          description={strings.settings.windowsAutoHideTopbar.about}
          checked={values.windowsAutoHideTopbar}
          onChange={(windowsAutoHideTopbar) => update({ windowsAutoHideTopbar })}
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
