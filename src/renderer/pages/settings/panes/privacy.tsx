// Privacy & Security: the ad blocker a new profile starts with, and what
// Wren sends to help improve it.

import { Group, SwitchRow } from "@/pages/settings/group";
import { strings } from "@/strings";
import type { PaneProps, PaneSetting } from "@/pages/settings/pane";

/** Its rows, for the search. */
export const privacySettings: PaneSetting[] = [
  strings.settings.adBlockerInNewProfiles,
  strings.settings.helpImproveWren
];

export function PrivacyPane({ settings: { values, update } }: PaneProps) {
  return (
    <Group>
      <SwitchRow
        label={strings.settings.adBlockerInNewProfiles.name}
        description={strings.settings.adBlockerInNewProfiles.about}
        checked={values.blockAdsInNewProfiles}
        onChange={(blockAdsInNewProfiles) => update({ blockAdsInNewProfiles })}
      />
      <SwitchRow
        label={strings.settings.helpImproveWren.name}
        description={strings.settings.helpImproveWren.about}
        checked={values.shareUsageData}
        onChange={(shareUsageData) => update({ shareUsageData })}
      />
    </Group>
  );
}
