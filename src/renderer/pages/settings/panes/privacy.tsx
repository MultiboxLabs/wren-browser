// Privacy & Security: the ad blocker a new profile starts with, and what
// Wren sends to help improve it.

import { Group, SwitchRow } from "@/components/settings/group";
import { strings } from "@/strings";
import type { PaneProps } from "@/pages/settings/pane";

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
