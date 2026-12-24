// What the menu of a space in the space switcher does. The menu is the app's
// (ipc/spaces.ts), and leaves all of it to the page: the space's icon and name
// are each edited in a popover hanging off its button, its theme beside the
// sidebar (space-theme.tsx), the Library opens at the spaces, and a dialog
// asks before the space is deleted. It acts on the space it was opened on,
// which need not be the one the window shows.

import { type ReactNode, useEffect, useRef, useState } from "react";
import { RenamePopover } from "@/components/sidebar/rename-popover";
import { useDeleteSpace } from "@/components/space/space-dialogs";
import { IconPopover } from "@/components/space/space-fields";
import { useHoldUntil } from "@/components/ui/hold";
import { type NewSpace, type SpaceEntry, spaces } from "@/ipc";
import { strings } from "@/strings";
import { logFailure } from "@/utils/log";

/** The popover on a space's button, which stays set as it closes, for its exit; `serial` makes each opening one of its own. */
type Editing = { space: number; edits: "icon" | "name"; open: boolean; serial: number };

const save = (space: SpaceEntry, change: Partial<NewSpace>) => void spaces.update(space.id, change).catch(logFailure);

export type SpaceActions = {
  /** A right click on a space, at a point in the page. */
  onMenu: (space: SpaceEntry, x: number, y: number) => void;
  /** The space with a popover open on its button, by its ID. */
  editing: number | null;
  /** The space's popover, if it has one, to draw in a positioned box as large as its button. */
  popoverOf: (space: SpaceEntry) => ReactNode;
  /** Asks before a space is deleted. */
  dialog: ReactNode;
};

/**
 * The actions of the switcher's spaces. `entries` are all of them, and
 * `drawn` the IDs of those the row has room for: a popover closes as its
 * space leaves the row. `onEditTheme` opens the theme's picker for one, and
 * `onManage` the Library at the spaces.
 */
export function useSpaceActions({
  entries,
  drawn,
  onEditTheme,
  onManage
}: {
  entries: SpaceEntry[];
  drawn: number[];
  onEditTheme: (space: SpaceEntry) => void;
  onManage: () => void;
}): SpaceActions {
  // The menu holds the floating sidebar out until it closes.
  const holdUntil = useHoldUntil();
  const deletion = useDeleteSpace(entries.length, async (id) => {
    await spaces.delete(id);
  });
  const [editing, setEditing] = useState<Editing | null>(null);
  const serial = useRef(0);
  const edit = (space: SpaceEntry, edits: Editing["edits"]) =>
    setEditing({ space: space.id, edits, open: true, serial: ++serial.current });
  const close = () => setEditing((editing) => editing && { ...editing, open: false });
  const open = editing?.open ? editing.space : null;
  const left = open !== null && !drawn.includes(open);
  useEffect(() => {
    if (left) close();
  }, [left]);

  const onMenu = (space: SpaceEntry, x: number, y: number) => {
    holdUntil(spaces.menu(x, y)).then((chosen) => {
      if (chosen === "change-space-icon") edit(space, "icon");
      else if (chosen === "rename-space") edit(space, "name");
      else if (chosen === "edit-space-theme") onEditTheme(space);
      else if (chosen === "manage-spaces") onManage();
      else if (chosen === "delete-space") deletion.ask(space);
    }, logFailure);
  };

  const onRename = (space: SpaceEntry, name: string | null) => {
    close();
    // A space always has a name.
    const next = name?.trim();
    if (next && next !== space.name) save(space, { name: next });
  };

  const popoverOf = (space: SpaceEntry) => {
    if (editing?.space !== space.id) return null;
    // Over the button, not the button: a popover coming or going leaves it as it is.
    const trigger = <span aria-hidden className="pointer-events-none absolute inset-0" />;
    return editing.edits === "icon" ? (
      <IconPopover
        key={editing.serial}
        icon={space.icon}
        onChange={(icon) => icon !== space.icon && save(space, { icon })}
        trigger={trigger}
        opened={{ open: editing.open, onOpenChange: (open) => !open && close() }}
      />
    ) : (
      <RenamePopover
        key={editing.serial}
        open={editing.open}
        name={space.name}
        onRename={(name) => onRename(space, name)}
        label={strings.sidebar.spaces.rename}
        fieldLabel={strings.library.editSpace.name}
        trigger={trigger}
      />
    );
  };

  return { onMenu, editing: open, popoverOf, dialog: deletion.dialog };
}
