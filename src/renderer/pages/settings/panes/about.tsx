// About shows the versions of Wren, Wren Runtime and Chromium in use, and
// opens the Acknowledgements page.

import { useEffect, useState } from "react";
import { Group, LinkRow, PageRow, Row } from "@/pages/settings/group";
import { hasApp, settings, type Versions } from "@/ipc";
import type { PaneProps, PaneSetting } from "@/pages/settings/pane";
import { aboutLinks, openSettingsLink } from "@/pages/settings/links";
import { strings } from "@/strings";
import { logFailure } from "@/utils/log";
import { acknowledgementsPage, acknowledgementsSettings } from "./acknowledgements";
import { WrenFlight } from "./wren-flight";

/** Its rows, for the search. */
export const aboutSettings: PaneSetting[] = [
  { name: strings.settings.about.name },
  { name: strings.settings.about.version({ version: "" }) },
  { name: strings.settings.about.channel },
  { name: strings.settings.about.runtime },
  { name: strings.settings.about.chromium },
  ...aboutLinks,
  ...acknowledgementsSettings,
  { name: strings.settings.about.copyright }
];

export function AboutPane({ settings: { values, read }, open }: PaneProps) {
  const [versions, setVersions] = useState<Versions | null>(null);
  useEffect(() => {
    if (hasApp) settings.versions().then(setVersions, logFailure);
  }, []);
  const channel = {
    dev: strings.settings.about.dev,
    beta: strings.settings.updateChannel.beta,
    stable: strings.settings.updateChannel.stable
  }[values.channel];
  return (
    <>
      <div className="flex flex-col items-center text-center">
        <WrenFlight />
        <h2 className="settings-display mt-2 font-semibold tracking-tight">{strings.settings.about.name}</h2>
        {versions && (
          <p className="mt-0.5 text-(--settings-label-2)">
            {strings.settings.about.version({ version: versions.app })}
          </p>
        )}
      </div>
      {(read || versions) && (
        <Group>
          {read && <VersionRow label={strings.settings.about.channel} value={channel} />}
          {versions && <VersionRow label={strings.settings.about.runtime} value={versions.runtime} />}
          {versions && <VersionRow label={strings.settings.about.chromium} value={versions.chromium} />}
        </Group>
      )}
      <Group>
        {aboutLinks.map(({ id, name }) => (
          <LinkRow key={id} label={name} onOpen={() => openSettingsLink(id)} />
        ))}
      </Group>
      <Group>
        <PageRow label={acknowledgementsPage.name} onOpen={() => open(acknowledgementsPage)} />
      </Group>
      <p className="settings-caption text-center">{strings.settings.about.copyright}</p>
    </>
  );
}

function VersionRow({ label, value }: { label: string; value: string }) {
  return <Row label={label} control={() => <span className="text-(--settings-label-2) tabular-nums">{value}</span>} />;
}
