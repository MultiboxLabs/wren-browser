// About shows the versions Wren is running, including the framework
// it loaded. Each version can be selected and copied.

import { useEffect, useState } from "react";
import { Group, LinkRow, Row } from "@/components/settings/group";
import { WrenTile } from "@/components/tile-icon";
import { hasApp, settings, type Versions } from "@/ipc";
import type { PaneProps } from "@/pages/settings/pane";
import { aboutLinks, openSettingsLink } from "@/pages/settings/links";
import { strings } from "@/strings";

export function AboutPane({ settings: { values, read } }: PaneProps) {
  const [versions, setVersions] = useState<Versions | null>(null);
  useEffect(() => {
    if (hasApp) settings.versions().then(setVersions, () => {});
  }, []);
  const channel = {
    dev: strings.settings.about.dev,
    beta: strings.settings.updateChannel.beta,
    stable: strings.settings.updateChannel.stable
  }[values.channel];
  return (
    <>
      <div className="flex flex-col items-center text-center">
        <WrenTile size={72} />
        <h2 className="mt-2 text-[22px] leading-7 font-semibold tracking-tight">{strings.settings.about.name}</h2>
        {versions && (
          <p className="mt-0.5 text-(--settings-label-2) select-text">
            {strings.settings.about.version({ version: versions.app })}
          </p>
        )}
      </div>
      <Group>
        {read && <VersionRow label={strings.settings.about.channel} value={channel} />}
        {versions && (
          <>
            <VersionRow label={strings.settings.about.runtime} value={versions.runtime} />
            <VersionRow label={strings.settings.about.chromium} value={versions.chromium} />
          </>
        )}
      </Group>
      <Group>
        {aboutLinks.map(({ id, name }) => (
          <LinkRow key={id} label={name} onOpen={() => openSettingsLink(id)} />
        ))}
      </Group>
      <p className="text-center text-(length:--settings-text-small) text-(--settings-label-2)">
        {strings.settings.about.copyright}
      </p>
    </>
  );
}

function VersionRow({ label, value }: { label: string; value: string }) {
  return (
    <Row
      label={label}
      control={() => <span className="text-(--settings-label-2) tabular-nums select-text">{value}</span>}
    />
  );
}
