// The dialogs of the Library's profiles: making one (which the sidebar's new
// space form opens too), renaming one, and deleting one. Each asks, and the
// profile is changed once the app says it is done; if the app can't, the
// dialog stays up, and says so in place of its description.

import { useState } from "react";
import { Dialog } from "@/components/ui/dialog/dialog";
import { TextField } from "@/components/ui/text-field";
import type { ProfileEntry } from "@/ipc";
import { strings } from "@/strings";

type ProfileDialogProps = {
  profile: ProfileEntry;
  open: boolean;
  onOpenChange: (open: boolean) => void;
};

export function CreateDialog({
  open,
  onOpenChange,
  onCreate
}: Omit<ProfileDialogProps, "profile"> & {
  /** Makes the profile; rejects if it can't be made. */
  onCreate: (name: string) => Promise<unknown>;
}) {
  const [name, setName] = useState("");
  const [failed, setFailed] = useState(false);
  return (
    <Dialog
      open={open}
      onOpenChange={onOpenChange}
      title={strings.library.newProfile.title}
      description={failed ? strings.library.newProfile.failed : strings.library.newProfile.body}
      action={{
        label: strings.library.newProfile.create,
        disabled: !name.trim(),
        onPress: () =>
          onCreate(name.trim()).catch((error) => {
            setFailed(true);
            throw error;
          })
      }}
    >
      <TextField
        value={name}
        onChange={(event) => {
          setName(event.target.value);
          setFailed(false);
        }}
        placeholder={strings.library.newProfile.name}
        aria-label={strings.library.newProfile.name}
      />
    </Dialog>
  );
}

export function RenameDialog({
  profile,
  open,
  onOpenChange,
  onRename
}: ProfileDialogProps & {
  /** Renames the profile; rejects if it can't be renamed. */
  onRename: (id: string, name: string) => Promise<void>;
}) {
  const [name, setName] = useState(profile.name);
  const [failed, setFailed] = useState(false);
  return (
    <Dialog
      open={open}
      onOpenChange={onOpenChange}
      title={strings.library.renameProfile.title}
      description={
        failed ? strings.library.renameProfile.failed : strings.library.renameProfile.body({ profile: profile.name })
      }
      action={{
        label: strings.library.renameProfile.rename,
        // Left as it is, a rename is not one.
        disabled: !name.trim() || name.trim() === profile.name,
        onPress: () =>
          onRename(profile.id, name.trim()).catch((error) => {
            setFailed(true);
            throw error;
          })
      }}
    >
      <TextField
        value={name}
        onChange={(event) => {
          setName(event.target.value);
          setFailed(false);
        }}
        onFocus={(event) => event.target.select()}
        placeholder={strings.library.newProfile.name}
        aria-label={strings.library.newProfile.name}
      />
    </Dialog>
  );
}

export function DeleteDialog({
  profile,
  open,
  onOpenChange,
  onDelete
}: ProfileDialogProps & {
  /** Deletes the profile; rejects if it can't be deleted. */
  onDelete: (id: string) => Promise<void>;
}) {
  const [failed, setFailed] = useState(false);
  return (
    <Dialog
      open={open}
      onOpenChange={onOpenChange}
      title={strings.library.deleteProfile.title({ profile: profile.name })}
      description={failed ? strings.library.deleteProfile.failed : strings.library.deleteProfile.body}
      action={{
        label: strings.common.buttons.delete,
        onPress: () =>
          onDelete(profile.id).catch((error) => {
            setFailed(true);
            throw error;
          })
      }}
    />
  );
}
