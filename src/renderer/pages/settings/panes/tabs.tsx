// Tabs sets how the tab switcher works, when unused tabs close and unload,
// whether Wren asks before moving tabs to another profile, and whether a video
// plays on in Picture in Picture.

import { ChoiceRow, Group, SwitchRow } from "@/pages/settings/group";
import { archiveAfterOptions, tabSwitcherOptions, unloadAfterOptions } from "@/pages/settings/options";
import { DEFAULT_SETTINGS } from "@/stores/settings";
import { strings } from "@/strings";
import type { PaneProps, PaneSetting } from "@/pages/settings/pane";

/** Its rows, for the search. */
export const tabsSettings: PaneSetting[] = [
  { ...strings.settings.tabSwitcher, options: tabSwitcherOptions },
  { ...strings.settings.archiveTabsAfter, options: archiveAfterOptions },
  { ...strings.settings.unloadTabsAfter, options: unloadAfterOptions },
  strings.settings.askBeforeMovingTabs,
  strings.settings.autoPictureInPicture
];

export function TabsPane({ settings: { values, update } }: PaneProps) {
  return (
    <Group>
      <ChoiceRow
        label={strings.settings.tabSwitcher.name}
        description={strings.settings.tabSwitcher.about}
        options={tabSwitcherOptions}
        chosen={values.tabSwitcher}
        byDefault={DEFAULT_SETTINGS.tabSwitcher}
        onChoose={(tabSwitcher) => update({ tabSwitcher })}
      />
      <ChoiceRow
        label={strings.settings.archiveTabsAfter.name}
        description={strings.settings.archiveTabsAfter.about}
        options={archiveAfterOptions}
        chosen={values.archiveAfter}
        byDefault={DEFAULT_SETTINGS.archiveAfter}
        onChoose={(archiveAfter) => update({ archiveAfter })}
      />
      <ChoiceRow
        label={strings.settings.unloadTabsAfter.name}
        description={strings.settings.unloadTabsAfter.about}
        options={unloadAfterOptions}
        chosen={values.unloadAfter}
        byDefault={DEFAULT_SETTINGS.unloadAfter}
        onChoose={(unloadAfter) => update({ unloadAfter })}
      />
      <SwitchRow
        label={strings.settings.askBeforeMovingTabs.name}
        description={strings.settings.askBeforeMovingTabs.about}
        checked={values.askBeforeProfileMove}
        onChange={(askBeforeProfileMove) => update({ askBeforeProfileMove })}
      />
      <SwitchRow
        label={strings.settings.autoPictureInPicture.name}
        description={strings.settings.autoPictureInPicture.about}
        checked={values.autoPictureInPicture}
        onChange={(autoPictureInPicture) => update({ autoPictureInPicture })}
      />
    </Group>
  );
}
