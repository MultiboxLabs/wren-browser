// The dialogs of a space's actions: editing it (its icon, name and theme),
// which the Library shows, and deleting it, which the space switcher's menu
// shows too. A space is made in the sidebar (sidebar/spaces/new-space.tsx). As
// the profile dialogs do, each asks, and the space is changed once the app says
// it is done; if the app can't, the dialog stays up, and says so in place of
// its description.

import { type ReactNode, useState } from "react";
import { Button } from "@/components/ui/button/button";
import { Dialog } from "@/components/ui/dialog/dialog";
import { TextField } from "@/components/ui/text-field";
import type { NewSpace, SpaceEntry, SpaceTheme } from "@/ipc";
import { useOpening } from "@/hooks/use-opening";
import { deleteSpace, updateSpace } from "@/stores/spaces";
import { strings } from "@/strings";
import { IconPopover, ThemePopover } from "./space-fields";
import { SpaceIcon } from "./space-icon";
import { ThemeSwatch } from "@/features/theme-picker/theme-swatch";

type DialogProps = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
};

export function EditSpaceDialog({
  space,
  open,
  onOpenChange
}: DialogProps & {
  space: SpaceEntry;
}) {
  const [name, setName] = useState(space.name);
  const [icon, setIcon] = useState(space.icon);
  const [theme, setTheme] = useState<SpaceTheme>(space.theme);
  const [failed, setFailed] = useState(false);
  const trimmed = name.trim();

  // What the edit changes, and only that.
  const change: Partial<NewSpace> = {
    ...(trimmed !== space.name && { name: trimmed }),
    ...(icon !== space.icon && { icon }),
    ...(JSON.stringify(theme) !== JSON.stringify(space.theme) && { theme })
  };

  return (
    <Dialog
      open={open}
      onOpenChange={onOpenChange}
      title={strings.library.editSpace.title}
      description={failed ? strings.library.editSpace.failed : strings.library.editSpace.body({ space: space.name })}
      action={{
        label: strings.common.buttons.save,
        disabled: !trimmed || Object.keys(change).length === 0,
        onPress: () =>
          updateSpace(space.id, change).catch((error) => {
            setFailed(true);
            throw error;
          })
      }}
    >
      <div className="flex flex-col gap-3">
        <div className="flex gap-2.5">
          <IconButton icon={icon} theme={theme} onChange={setIcon} />
          <TextField
            autoFocus
            value={name}
            onChange={(event) => {
              setName(event.target.value);
              setFailed(false);
            }}
            onFocus={(event) => event.target.select()}
            placeholder={strings.library.editSpace.name}
            aria-label={strings.library.editSpace.name}
            className="flex-1"
          />
        </div>
        <ThemeButton theme={theme} onChange={setTheme} />
      </div>
    </Dialog>
  );
}

/**
 * Asks before a space is deleted, or says why it can't be if it is the only
 * one of the app's `count`: `ask` opens the dialog, to draw with what asks.
 */
export function useDeleteSpace(count: number): { ask: (space: SpaceEntry) => void; dialog: ReactNode } {
  // Whether the space was the last stays as it was asked, as the dialog goes.
  const { opening, show, close } = useOpening<{ space: SpaceEntry; last: boolean }>();
  const ask = (space: SpaceEntry) => show({ space, last: count <= 1 });
  if (!opening) return { ask, dialog: null };
  const { space, last } = opening.value;
  const props = { space, open: opening.open, onOpenChange: (open: boolean) => !open && close() };
  const dialog = last ? (
    <CannotDeleteSpaceAlert key={opening.key} {...props} />
  ) : (
    <DeleteSpaceDialog key={opening.key} {...props} />
  );
  return { ask, dialog };
}

function DeleteSpaceDialog({
  space,
  open,
  onOpenChange
}: DialogProps & {
  space: SpaceEntry;
}) {
  const [failed, setFailed] = useState(false);
  return (
    <Dialog
      open={open}
      onOpenChange={onOpenChange}
      title={strings.library.deleteSpace.title({ space: space.name })}
      description={failed ? strings.library.deleteSpace.failed : strings.library.deleteSpace.body}
      action={{
        label: strings.common.buttons.delete,
        onPress: () =>
          deleteSpace(space.id).catch((error) => {
            setFailed(true);
            throw error;
          })
      }}
    />
  );
}

/** Says why the app's last space is not deleted; it has nothing to ask. */
function CannotDeleteSpaceAlert({
  space,
  open,
  onOpenChange
}: DialogProps & {
  space: SpaceEntry;
}) {
  return (
    <Dialog
      open={open}
      onOpenChange={onOpenChange}
      title={strings.library.lastSpace.title({ space: space.name })}
      description={strings.library.lastSpace.body}
      cancel={null}
      action={{ label: strings.common.buttons.ok, onPress: () => {} }}
    />
  );
}

/** The space's icon on its theme, as a field's square, which opens the icons. */
function IconButton({ icon, theme, onChange }: { icon: string; theme: SpaceTheme; onChange: (icon: string) => void }) {
  return (
    <IconPopover
      icon={icon}
      onChange={onChange}
      trigger={
        <Button shape="none" label={strings.library.editSpace.icon} className="size-9 rounded-[9px]">
          <ThemeSwatch theme={theme} className="size-9 rounded-[9px]">
            <SpaceIcon icon={icon} />
          </ThemeSwatch>
        </Button>
      }
    />
  );
}

/** The theme, drawn on a bar that opens the picker. */
function ThemeButton({ theme, onChange }: { theme: SpaceTheme; onChange: (theme: SpaceTheme) => void }) {
  return (
    <ThemePopover
      theme={theme}
      onChange={onChange}
      trigger={
        <Button shape="none" className="h-9 w-full rounded-field">
          <ThemeSwatch theme={theme} className="h-9 w-full rounded-field" contentClassName="font-medium">
            {strings.library.editSpace.theme}
          </ThemeSwatch>
        </Button>
      }
    />
  );
}
