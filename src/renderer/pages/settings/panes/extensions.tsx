// Extensions: the way to Chromium's page that manages them, and to the Chrome
// Web Store. Each profile has its own, so the pane lists none.

import { Group, LinkRow } from "@/components/settings/group";
import { openSettingsLink } from "@/pages/settings/links";
import { strings } from "@/strings";

export function ExtensionsPane() {
  return (
    <Group>
      <LinkRow label={strings.settings.extensions.manage} onOpen={() => openSettingsLink("extensions")} />
      <LinkRow label={strings.settings.extensions.add} onOpen={() => openSettingsLink("chromeWebStore")} />
    </Group>
  );
}
