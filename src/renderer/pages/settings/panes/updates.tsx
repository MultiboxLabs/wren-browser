// Updates: whether Wren updates itself, and whether to betas.

import { Group, SwitchRow } from "@/components/settings/group";
import type { Channel } from "@/ipc";
import { strings } from "@/strings";
import type { PaneProps } from "@/pages/settings/pane";

/** Search and the row use the same wording. Dev builds have no Beta Updates setting. */
export function betaUpdatesSetting(channel: Channel | undefined) {
  if (!channel || channel === "dev") return null;
  return {
    name: strings.settings.betaUpdates.name,
    about: channel === "beta" ? strings.settings.betaUpdates.aboutOnBeta : strings.settings.betaUpdates.about
  };
}

export function UpdatesPane({ settings: { values, update } }: PaneProps) {
  const beta = betaUpdatesSetting(values.channel);
  return (
    <Group>
      <SwitchRow
        label={strings.settings.automaticUpdates.name}
        description={strings.settings.automaticUpdates.about}
        checked={values.automaticUpdates}
        onChange={(automaticUpdates) => update({ automaticUpdates })}
      />
      {beta && (
        <SwitchRow
          label={beta.name}
          description={beta.about}
          checked={values.betaUpdates}
          onChange={(betaUpdates) => update({ betaUpdates })}
        />
      )}
    </Group>
  );
}
