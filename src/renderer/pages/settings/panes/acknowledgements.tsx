// Acknowledgements, a page of About: whose work inspired Wren, then what
// Wren ships from others, each opening its page in a browser tab.

import { Group, LinkRow } from "@/components/settings/group";
import type { Page } from "@/pages/settings/pane";
import { acknowledgementGroups, openSettingsLink } from "@/pages/settings/links";
import { strings } from "@/strings";

function AcknowledgementsPage() {
  return acknowledgementGroups.map(({ title, links }) => (
    <Group key={title} title={title}>
      {links.map(({ id, name, about }) => (
        <LinkRow key={id} label={name} description={about} onOpen={() => openSettingsLink(id)} />
      ))}
    </Group>
  ));
}

export const acknowledgementsPage: Page = {
  id: "acknowledgements",
  name: strings.settings.acknowledgements.name,
  Content: AcknowledgementsPage
};
