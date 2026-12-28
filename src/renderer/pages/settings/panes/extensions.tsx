// Extensions: the way to Chromium's page that manages them, and to the Chrome
// Web Store. Each profile has its own, so the pane lists none.

import { Group, LinkRow } from "@/pages/settings/group";
import type { PaneSetting } from "@/pages/settings/pane";
import { openSettingsLink } from "@/pages/settings/links";
import { strings } from "@/strings";

/** Its rows, for the search. */
export const extensionsSettings: PaneSetting[] = [
  { name: strings.settings.extensions.manage },
  { name: strings.settings.extensions.add }
];

export function ExtensionsPane() {
  return (
    <Group>
      <LinkRow label={strings.settings.extensions.manage} onOpen={() => openSettingsLink("extensions")} />
      <LinkRow label={strings.settings.extensions.add} onOpen={() => openSettingsLink("chromeWebStore")} />
    </Group>
  );
}
