// Tabs sets when unused tabs close, whether Wren asks before moving tabs to
// another profile, and whether a video plays on in Picture in Picture.

import { ChoiceRow, Group, SwitchRow } from "@/components/settings/group";
import { archiveAfterOptions, DEFAULT_ARCHIVE_AFTER } from "@/state/settings";
import { strings } from "@/strings";
import type { PaneProps } from "@/pages/settings/pane";

export function TabsPane({ settings: { values, update } }: PaneProps) {
  return (
    <Group>
      <ChoiceRow
        label={strings.settings.archiveTabsAfter.name}
        description={strings.settings.archiveTabsAfter.about}
        options={archiveAfterOptions}
        chosen={values.archiveAfter}
        byDefault={DEFAULT_ARCHIVE_AFTER}
        onChoose={(archiveAfter) => update({ archiveAfter })}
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
