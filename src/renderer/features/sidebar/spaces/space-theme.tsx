// Editing a space's theme, from its menu in the space switcher
// (space-actions.tsx). The window is the preview: it goes to the space, and is
// drawn with the theme as it is picked (`pickTheme`, space-provider.tsx), and the
// picker is beside the sidebar, which it leaves in sight. Save keeps the theme.
// Closed any other way, by Cancel, Escape, a press elsewhere, or going to
// another space or the Library, it leaves the theme as it was.

import { type ReactNode, useEffect, useRef, useState } from "react";
import { ThemePopover } from "@/features/space/space-fields";
import { PickerAnswers } from "@/features/theme-picker/answers";
import type { SpaceEntry } from "@/ipc";
import { useShownSpace, useSwitchSpace, useThemePicking } from "@/features/space/space-provider";
import { useSpaceList } from "@/stores/window-space";
import { logFailure } from "@/utils/log";

/**
 * `edit` opens the picker for a space, and `popover` is it, to draw in the
 * sidebar's own box, which it is placed by. `libraryOpen`: the Library is in
 * the sidebar's place.
 */
export function useSpaceThemeEditor(libraryOpen: boolean): { edit: (space: SpaceEntry) => void; popover: ReactNode } {
  const shown = useShownSpace();
  const { spaces } = useSpaceList();
  const { show } = useSwitchSpace();
  const { pickTheme } = useThemePicking();
  // The space edited, which stays set as the popover closes, for its exit;
  // `serial` makes each opening one of its own.
  const [editing, setEditing] = useState<{ space: number; open: boolean; serial: number } | null>(null);
  const serial = useRef(0);
  // The window has come to the space, so its going to another leaves it.
  const arrived = useRef(false);

  const edit = (space: SpaceEntry) => {
    arrived.current = space.id === shown.id;
    setEditing({ space: space.id, open: true, serial: ++serial.current });
    pickTheme({ id: space.id, theme: space.theme });
    show(space.id);
  };
  // A theme that was not saved goes with it.
  const close = () => {
    setEditing((editing) => editing && { ...editing, open: false });
    pickTheme(null);
  };

  const open = editing?.open ? editing.space : null;
  useEffect(() => {
    if (open === null) return;
    if (shown.id === open) arrived.current = true;
    if (libraryOpen || (arrived.current && shown.id !== open)) close();
  }, [open, shown.id, libraryOpen]);

  const space = spaces.find(({ id }) => id === editing?.space);
  const popover = editing && space && (
    <ThemePopover
      key={editing.serial}
      theme={space.theme}
      // Only while one is picked: a drag may go on as Escape lets go of it.
      onChange={(theme) => pickTheme((picked) => picked && { id: space.id, theme })}
      // Past the padding the floating sidebar's panel has at its right, or
      // docked, the gap to the page, and 5 points more, so the two edges stand
      // apart. It has no width, as its box would be a drag region over the
      // sidebar (index.css).
      trigger={<span aria-hidden className="absolute inset-y-0 -right-3.25 w-0" />}
      opened={{ open: editing.open, onOpenChange: (open) => !open && close() }}
      answers={<Answers space={space} onClose={close} />}
    />
  );
  return { edit, popover };
}

/** Cancel, and Save, once the theme is another. If the app can't save it, the picker stays, and says so. */
function Answers({ space, onClose }: { space: SpaceEntry; onClose: () => void }) {
  const { pickedTheme, savePickedTheme } = useThemePicking();
  const [saving, setSaving] = useState(false);
  const [failed, setFailed] = useState(false);
  const changed = pickedTheme !== null && JSON.stringify(pickedTheme.theme) !== JSON.stringify(space.theme);
  const save = () => {
    setSaving(true);
    setFailed(false);
    savePickedTheme().then(onClose, (error) => {
      logFailure(error);
      setSaving(false);
      setFailed(true);
    });
  };
  return <PickerAnswers changed={changed} saving={saving} failed={failed} onCancel={onClose} onSave={save} />;
}
