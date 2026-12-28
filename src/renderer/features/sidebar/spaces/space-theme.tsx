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
import { useOpening } from "@/hooks/use-opening";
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
  const { opening, show: showPopover, close: closePopover } = useOpening<number>();
  // The window has come to the space, so its going to another leaves it.
  const arrived = useRef(false);

  const edit = (space: SpaceEntry) => {
    arrived.current = space.id === shown.id;
    showPopover(space.id);
    pickTheme({ id: space.id, theme: space.theme });
    show(space.id);
  };
  // A theme that was not saved goes with it.
  const close = () => {
    closePopover();
    pickTheme(null);
  };

  const open = opening?.open ? opening.value : null;
  useEffect(() => {
    if (open === null) return;
    if (shown.id === open) arrived.current = true;
    if (libraryOpen || (arrived.current && shown.id !== open)) close();
  }, [open, shown.id, libraryOpen]);

  const space = spaces.find(({ id }) => id === opening?.value);
  const popover = opening && space && (
    <ThemePopover
      key={opening.key}
      theme={space.theme}
      // Only while one is picked: a drag may go on as Escape lets go of it.
      onChange={(theme) => pickTheme((picked) => picked && { id: space.id, theme })}
      // Past the padding the floating sidebar's panel has at its right, or
      // docked, the gap to the page, and 5 points more, so the two edges stand
      // apart. It has no width, as its box would be a drag region over the
      // sidebar (index.css).
      trigger={<span aria-hidden className="absolute inset-y-0 -right-3.25 w-0" />}
      opened={{ open: opening.open, onOpenChange: (open) => !open && close() }}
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
