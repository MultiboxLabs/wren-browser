// General puts the default browser beside the choice of where Wren opens
// links from other apps. More Settings opens the rest in a tab.

import { DefaultBrowserRow } from "@/components/default-browser";
import { ChoiceRow, Group, LinkRow } from "@/components/settings/group";
import { hasApp, settings } from "@/ipc";
import type { PaneProps } from "@/pages/settings/pane";
import { DEFAULT_LINKS_FROM_APPS, linksFromAppsOptions, useDefaultBrowser } from "@/state/settings";
import { strings } from "@/strings";

export function GeneralPane({ settings: { values, update } }: PaneProps) {
  const defaultBrowser = useDefaultBrowser();
  return (
    <>
      <Group>
        {defaultBrowser.state && <DefaultBrowserRow state={defaultBrowser.state} onSet={defaultBrowser.set} />}
        <ChoiceRow
          label={strings.settings.openUrlsIn.name}
          options={linksFromAppsOptions}
          chosen={values.linksFromApps}
          byDefault={DEFAULT_LINKS_FROM_APPS}
          onChoose={(linksFromApps) => update({ linksFromApps })}
        />
      </Group>
      <Group>
        <LinkRow
          to="outside"
          label={strings.settings.moreSettings.name}
          description={strings.settings.moreSettings.about}
          onPress={() => {
            if (hasApp) settings.showChromium().catch(() => {});
          }}
        />
      </Group>
    </>
  );
}
