// Shortcuts lists the main menu's commands by what they act on (the
// shortcuts in state/shortcuts.ts), each with what changes it at the row's
// end: a button that restores its default once it differs, its keys, which
// a press records again, and who gets them when a site uses them too, a
// globe for the site and the wren for Wren, whose menu changes it.

import { Globe, RotateCcw } from "lucide-react";
import { type ReactElement, useState } from "react";
import { WrenMark } from "@/components/icons";
import { Group, Row } from "@/components/settings/group";
import { ShortcutField } from "@/components/settings/shortcut-field";
import { Button } from "@/components/ui/button";
import type { Icon } from "@/components/ui/glyph";
import { Menu } from "@/components/ui/menu";
import {
  chooseKeys,
  choosePreference,
  commandWith,
  type Preference,
  preferenceOptions,
  restoreDefault,
  SHORTCUT_GROUPS,
  type ShortcutCommand,
  useShortcut
} from "@/state/shortcuts";
import { strings } from "@/strings";
import type { Keys } from "@/ipc";
import { formatKeys } from "@/utils/shortcut";

/** The size of the icons at a row's end, the globe's and the wren's alike. */
const ICON = 14;

/** A small button at a row's end, beside its keys, as tall as they are. */
const ICON_BUTTON =
  "no-drag grid size-(--settings-control-height) place-items-center rounded-(--settings-control-radius)";

/** Each preference's icon: a Lucide icon, or a mark drawn as it is. */
const PREFERENCE_ICONS: Record<Preference, { icon: Icon } | { mark: ReactElement }> = {
  site: { icon: Globe },
  wren: { mark: <WrenMark size={ICON} /> }
};

export function ShortcutsPane() {
  return (
    <>
      {SHORTCUT_GROUPS.map(({ title, commands }) => (
        <Group key={title} title={title}>
          {commands.map((command) => (
            <ShortcutRow key={command.id} command={command} />
          ))}
        </Group>
      ))}
    </>
  );
}

/** Keys another command has, which recording them here would take from it. */
type Taken = { keys: Keys; by: ShortcutCommand };

function ShortcutRow({ command }: { command: ShortcutCommand }) {
  const { keys, preference, changed } = useShortcut(command);
  const [taken, setTaken] = useState<Taken>();
  // Refuse keys another command has, and say which, until recording stops.
  const record = (next: Keys | null) => {
    const by = next && commandWith(next, command);
    if (next && by) {
      setTaken({ keys: next, by });
      return false;
    }
    chooseKeys(command, next);
    return true;
  };
  return (
    <Row
      label={command.name}
      description={taken && strings.settings.shortcuts.taken({ keys: formatKeys(taken.keys), command: taken.by.name })}
      control={({ labelId, descriptionId }) => (
        // A little closer than a row's controls, as the three change one shortcut.
        <span className="flex items-center gap-1.5">
          {changed && (
            <Button
              variant="bare"
              shape="none"
              icon={RotateCcw}
              // A point smaller: its arrow fills more of its box than the globe does.
              iconSize={ICON - 1}
              label={strings.settings.shortcuts.restoreDefault}
              className={ICON_BUTTON}
              onClick={() => restoreDefault(command)}
            />
          )}
          <ShortcutField
            keys={keys}
            onRecord={record}
            onStop={() => setTaken(undefined)}
            labelledBy={labelId}
            describedBy={descriptionId}
          />
          <PreferenceMenu command={command} preference={preference} />
        </span>
      )}
    />
  );
}

/** Who gets the row's keys when a site uses them too, as an icon, whose menu changes it. */
function PreferenceMenu({ command, preference }: { command: ShortcutCommand; preference: Preference }) {
  const shown = PREFERENCE_ICONS[preference];
  return (
    <Menu
      align="end"
      checked={preference}
      onSelect={(chosen) => choosePreference(command, chosen)}
      items={preferenceOptions.map(({ id, label }) => ({
        id,
        label: id === command.prefers ? strings.settings.choices.byDefault({ choice: label }) : label,
        ...PREFERENCE_ICONS[id]
      }))}
      trigger={
        <Button
          variant="bare"
          shape="none"
          icon={"icon" in shown ? shown.icon : shown.mark}
          iconSize={ICON}
          label={preferenceOptions.find(({ id }) => id === preference)?.label}
          className={ICON_BUTTON}
        />
      }
    />
  );
}
