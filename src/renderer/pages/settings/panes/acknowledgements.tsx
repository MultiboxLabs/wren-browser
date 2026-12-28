// Acknowledgements, a page of About: whose work inspired Wren, then what
// Wren ships from others, each opening its page in a browser tab.

import { Group, LinkRow } from "@/pages/settings/group";
import type { Page, PaneSetting } from "@/pages/settings/pane";
import { acknowledgementGroups, openSettingsLink } from "@/pages/settings/links";
import { strings } from "@/strings";
import { isMac } from "@/utils/platform";

function AcknowledgementsPage() {
  // One platform's credits, such as its updater's, show on it alone.
  const current = isMac() ? "macos" : "windows";
  return acknowledgementGroups.map(({ title, links }) => {
    const visible = links.filter(({ platform }) => !platform || platform.includes(current));
    if (visible.length === 0) return null;
    return (
      <Group key={title} title={title}>
        {visible.map(({ id, name, about }) => (
          <LinkRow key={id} label={name} description={about} onOpen={() => openSettingsLink(id)} />
        ))}
      </Group>
    );
  });
}

/** The page, by its name and all it lists, for About's search. */
export const acknowledgementsSettings: PaneSetting[] = [
  { name: strings.settings.acknowledgements.name },
  ...acknowledgementGroups.flatMap(({ title, links }) => [{ name: title }, ...links])
];

export const acknowledgementsPage: Page = {
  id: "acknowledgements",
  name: strings.settings.acknowledgements.name,
  Content: AcknowledgementsPage
};
