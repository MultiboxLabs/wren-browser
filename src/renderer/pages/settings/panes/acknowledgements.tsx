// Acknowledgements, a page of About: whose work inspired Wren, then what
// Wren ships from others, each opening its page in a browser tab.

import { Group, LinkRow } from "@/components/settings/group";
import type { Page } from "@/pages/settings/pane";
import { acknowledgementGroups, openSettingsLink } from "@/pages/settings/links";
import { strings } from "@/strings";
import { isMac } from "@/utils/platform";

function AcknowledgementsPage() {
  // What Wren ships on macOS alone, such as its updater, only there.
  const mac = isMac();
  return acknowledgementGroups.map(({ title, links }) => {
    const visible = mac ? links : links.filter((link) => !link.macosOnly);
    return (
      <Group key={title} title={title}>
        {visible.map(({ id, name, about }) => (
          <LinkRow key={id} label={name} description={about} onOpen={() => openSettingsLink(id)} />
        ))}
      </Group>
    );
  });
}

export const acknowledgementsPage: Page = {
  id: "acknowledgements",
  name: strings.settings.acknowledgements.name,
  Content: AcknowledgementsPage
};
