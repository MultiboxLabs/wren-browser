// Shortcuts lists the commands with keys by what they act on (the groups in
// stores/shortcuts.ts), with a search in the title bar that opens from its
// button, by name or by key
// (pages/settings/panes/shortcuts/shortcut-search.tsx). Each row has what
// changes it at its end: a button that restores its default once it differs,
// its keys, which a press records again, and who gets them when a site uses
// them too, a globe for the site and the wren for Wren, whose menu changes
// it, or a greyed-out wren for a key Wren always gets. The main process keeps
// each change and runs the keys, and says when it can't give a command the
// keys recorded.

import { Globe, RotateCcw } from "lucide-react";
import { type ReactElement, useState } from "react";
import { WrenMark } from "@/components/icons/icons";
import { PaneToolbar } from "@/pages/settings/frame";
import { Group, Row } from "@/pages/settings/group";
import type { PaneSetting } from "@/pages/settings/pane";
import { ShortcutField } from "./shortcut-field";
import { NO_QUERY, type ShortcutQuery, ShortcutSearch } from "./shortcut-search";
import { Button } from "@/components/ui/button/button";
import type { Icon } from "@/components/ui/glyph";
import { Menu } from "@/components/ui/menu/menu";
import { Tooltip } from "@/components/ui/tooltip/tooltip";
import { type Fixed, hasApp, type Keys, type Owner, type Preference, type Shortcut, shortcuts } from "@/ipc";
import {
  commandName,
  groupOf,
  preferenceOptions,
  SHORTCUT_GROUPS,
  type ShortcutCommand,
  type ShortcutGroup,
  searchShortcuts,
  shortcutsHolding
} from "@/pages/settings/panes/shortcuts/commands";
import { useShortcut, useShortcuts } from "@/stores/shortcuts";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { logFailure, logFailureThen } from "@/utils/log";
import { formatKeys, formatModifiers } from "@/utils/shortcut";

/** The size of the icons at a row's end, the globe's and the wren's alike. */
const ICON = 14;

/** A small button at a row's end, beside its keys, as tall as they are. */
const ICON_BUTTON =
  "settings-icon-button no-drag grid size-(--settings-control-height) place-items-center rounded-(--settings-control-radius)";

/** Each preference's icon: a Lucide icon, or a mark drawn as it is. */
const PREFERENCE_ICONS: Record<Preference, { icon: Icon } | { mark: ReactElement }> = {
  site: { icon: Globe },
  wren: { mark: <WrenMark size={ICON} /> }
};

/** Its rows, for the search. */
export const shortcutsSettings: PaneSetting[] = [
  ...SHORTCUT_GROUPS.flatMap(({ commands }) => commands.map(({ name }) => ({ name, options: preferenceOptions }))),
  { name: strings.settings.shortcuts.restoreDefault }
];

export function ShortcutsPane() {
  const { query, search, found } = useSearch();
  return (
    <>
      <PaneToolbar>
        <ShortcutSearch query={query} onChange={search} />
      </PaneToolbar>
      {"groups" in found ? (
        found.groups.map(({ title, commands }) => (
          <Group key={title} title={title}>
            {commands.map((command) => (
              <ShortcutRow key={command.id} command={command} />
            ))}
          </Group>
        ))
      ) : (
        <p role="status" className="p-(--settings-row-padding) text-center text-(--settings-label-2)">
          {found.none}
        </p>
      )}
    </>
  );
}

/** What a search finds: groups of commands, or why it finds none. */
type Found = { groups: ShortcutGroup[] } | { none: string };

/** The keys searched for last, and what the main process said has them. */
type Owned = { keys: Keys; owner: Owner };

/**
 * The pane's search, and what it finds. For a shortcut pressed, the main
 * process says what has it, and the pane shows what it said last, until it
 * says again.
 */
function useSearch() {
  const [query, setQuery] = useState<ShortcutQuery>(NO_QUERY);
  const [owned, setOwned] = useState<Owned>();
  const all = useShortcuts();
  const search = (next: ShortcutQuery) => {
    setQuery(next);
    if (next.by !== "key" || !next.keys || !hasApp) return;
    // Asked again only for a new key, not as modifiers are held over it.
    if (query.by === "key" && next.keys === query.keys) return;
    const keys = next.keys;
    shortcuts.owner(keys).then((owner) => setOwned({ keys, owner }), logFailure);
  };
  return { query, search, found: find(query, owned, all) };
}

/**
 * What `query` finds. By name, the groups say. By key, while modifiers are
 * held, the commands whose keys hold them, as `all` has them; and for a
 * shortcut pressed, what `owned` says has it. Every command until then.
 */
function find(query: ShortcutQuery, owned: Owned | undefined, all: ReadonlyMap<string, Shortcut> | undefined): Found {
  if (query.by === "name") {
    const groups = searchShortcuts(query.text);
    return groups.length > 0 ? { groups } : { none: strings.settings.window.noResults };
  }
  if (query.holding) {
    const groups = shortcutsHolding(query.holding, all);
    return groups.length > 0
      ? { groups }
      : { none: strings.settings.shortcuts.unused({ keys: formatModifiers(query.holding) }) };
  }
  if (!query.keys || !owned) return { groups: SHORTCUT_GROUPS };
  const keys = formatKeys(owned.keys);
  switch (owned.owner.kind) {
    case "command":
      return { groups: groupOf(owned.owner.id) };
    case "wren":
      return { none: strings.settings.shortcuts.reserved({ keys }) };
    case "nobody":
      return { none: strings.settings.shortcuts.unused({ keys }) };
  }
}

function ShortcutRow({ command }: { command: ShortcutCommand }) {
  const shortcut = useShortcut(command.id);
  // Why the keys recorded last can't be the command's, until recording stops.
  const [refusal, setRefusal] = useState<string>();
  const record = async (keys: Keys | null) => {
    const answer = await shortcuts.record(command.id, keys).catch(logFailureThen(() => undefined));
    if (keys && answer?.kind === "used") {
      setRefusal(strings.settings.shortcuts.taken({ keys: formatKeys(keys), command: commandName(answer.by) }));
    } else if (keys && answer?.kind === "reserved") {
      setRefusal(strings.settings.shortcuts.reserved({ keys: formatKeys(keys) }));
    }
    return answer?.kind === "set";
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
                onClick={() => shortcuts.restoreDefault(command.id).catch(logFailure)}
              />
            )}
            <ShortcutField
              keys={shortcut.keys}
              onRecord={record}
              onRecording={(on) => !on && setRefusal(undefined)}
              labelledBy={labelId}
              describedBy={descriptionId}
            />
            {shortcut.fixed ? <FixedPreference why={shortcut.fixed} /> : <PreferenceMenu shortcut={shortcut} />}
          </span>
        ) : (
          // Until the main process says, the room the controls will take.
          <span aria-hidden className="h-(--settings-control-height)" />
        )
      }
    />
  );
}

/** What the greyed-out wren says of each reason. */
const FIXED_LABELS: Record<Fixed, string> = {
  inEveryApp: strings.settings.shortcuts.inEveryApp,
  whileHeld: strings.settings.shortcuts.alwaysWren
};

/**
 * In place of the preference of a command whose key Wren always gets: the
 * wren, greyed out as a control that can't change, in the column of the
 * others' icons.
 */
function FixedPreference({ why }: { why: Fixed }) {
  return (
    <Tooltip label={FIXED_LABELS[why]}>
      <span role="img" aria-label={FIXED_LABELS[why]} className={cn(ICON_BUTTON, "glyph-4")}>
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
      onSelect={(chosen) => shortcuts.prefer(shortcut.id, chosen).catch(logFailure)}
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
