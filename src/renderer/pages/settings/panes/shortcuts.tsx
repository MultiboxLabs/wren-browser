// Shortcuts lists the commands with keys by what they act on (the groups
// in state/shortcuts.ts), each with what changes it at the row's end: a
// button that restores its default once it differs, its keys, which a press
// records again, and who gets them when a site uses them too, a globe for
// the site and the wren for Wren, whose menu changes it, or a greyed-out
// wren for a key that works in every app. The main process keeps each
// change and runs the keys, and says when it can't give a command the keys
// recorded.

import { Globe, RotateCcw } from "lucide-react";
import { type ReactElement, useState } from "react";
import { WrenMark } from "@/components/icons";
import { Group, Row } from "@/components/settings/group";
import { ShortcutField } from "@/components/settings/shortcut-field";
import { Button } from "@/components/ui/button";
import type { Icon } from "@/components/ui/glyph";
import { Menu } from "@/components/ui/menu";
import { Tooltip } from "@/components/ui/tooltip";
import { type Keys, type Preference, type Shortcut, shortcuts } from "@/ipc";
import { commandName, preferenceOptions, SHORTCUT_GROUPS, type ShortcutCommand, useShortcut } from "@/state/shortcuts";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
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

function ShortcutRow({ command }: { command: ShortcutCommand }) {
  const shortcut = useShortcut(command.id);
  // Why the keys recorded last can't be the command's, until recording stops.
  const [refusal, setRefusal] = useState<string>();
  const record = async (keys: Keys | null) => {
    const answer = await shortcuts.record(command.id, keys).catch(() => undefined);
    if (keys && answer?.kind === "used") {
      setRefusal(strings.settings.shortcuts.taken({ keys: formatKeys(keys), command: commandName(answer.by) }));
    } else if (keys && answer?.kind === "reserved") {
      setRefusal(strings.settings.shortcuts.reserved({ keys: formatKeys(keys) }));
    }
    return answer?.kind === "set";
  };
  const recording = (on: boolean) => {
    if (!on) setRefusal(undefined);
    shortcuts.setRecording(on).catch(() => {});
  };
  return (
    <Row
      label={command.name}
      description={refusal}
      control={({ labelId, descriptionId }) =>
        shortcut ? (
          // A little closer than a row's controls, as the three change one shortcut.
          <span className="flex items-center gap-1.5">
            {shortcut.changed && (
              <Button
                variant="bare"
                shape="none"
                icon={RotateCcw}
                // A point smaller: its arrow fills more of its box than the globe does.
                iconSize={ICON - 1}
                label={strings.settings.shortcuts.restoreDefault}
                className={ICON_BUTTON}
                onClick={() => shortcuts.restoreDefault(command.id).catch(() => {})}
              />
            )}
            <ShortcutField
              keys={shortcut.keys}
              onRecord={record}
              onRecording={recording}
              labelledBy={labelId}
              describedBy={descriptionId}
            />
            {shortcut.inEveryApp ? <InEveryApp /> : <PreferenceMenu shortcut={shortcut} />}
          </span>
        ) : (
          // Until the main process says, the room the controls will take.
          <span aria-hidden className="h-(--settings-control-height)" />
        )
      }
    />
  );
}

/**
 * In place of the preference of a command whose key works in every app, so
 * that no site gets it first: the wren, greyed out as a control that can't
 * change, in the column of the others' icons.
 */
function InEveryApp() {
  return (
    <Tooltip label={strings.settings.shortcuts.inEveryApp}>
      <span role="img" aria-label={strings.settings.shortcuts.inEveryApp} className={cn(ICON_BUTTON, "glyph-4")}>
        <WrenMark size={ICON} />
      </span>
    </Tooltip>
  );
}

/** Who gets the command's keys when a site uses them too, as an icon, whose menu changes it. */
function PreferenceMenu({ shortcut }: { shortcut: Shortcut }) {
  const shown = PREFERENCE_ICONS[shortcut.preference];
  return (
    <Menu
      align="end"
      checked={shortcut.preference}
      onSelect={(chosen) => shortcuts.prefer(shortcut.id, chosen).catch(() => {})}
      items={preferenceOptions.map(({ id, label }) => ({
        id,
        label: id === shortcut.defaultPreference ? strings.settings.choices.byDefault({ choice: label }) : label,
        ...PREFERENCE_ICONS[id]
      }))}
      trigger={
        <Button
          variant="bare"
          shape="none"
          icon={"icon" in shown ? shown.icon : shown.mark}
          iconSize={ICON}
          label={preferenceOptions.find(({ id }) => id === shortcut.preference)?.label}
          className={ICON_BUTTON}
        />
      }
    />
  );
}
