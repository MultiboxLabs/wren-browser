// The Library's profiles: the list, with how many spaces each has, and what
// can be done to one (opening a window for it, renaming it, turning its ad
// blocker on or off, deleting it).

import { AppWindow, Pencil, ShieldCheck, ShieldOff, Trash2 } from "lucide-react";
import { AnimatePresence } from "motion/react";
import { useOpening } from "@/hooks/use-opening";
import type { AdBlock, ProfileEntry } from "@/ipc";
import { openProfileWindow, reloadProfiles, useProfiles } from "@/stores/profiles";
import { useSpaces } from "@/stores/spaces";
import { useAdBlock } from "./ad-block";
import { ListRow } from "@/components/ui/list-row";
import { Loading } from "@/components/ui/loading";
import { strings } from "@/strings";
import { cssColor } from "@/utils/theme/color";
import { DeleteDialog, RenameDialog } from "./profile-dialogs";
import { Empty, type ListProps, LoadFailed, matches, type RowAction, RowActions, Trailing } from "./rows";

/** The dialog up for a profile. */
type Asked = { kind: "rename" | "delete"; profile: ProfileEntry };

export function Profiles({ query, selected, onSelect }: ListProps) {
  const { list: profiles, failed } = useProfiles();
  // Each profile's are counted in its row.
  const { list: spaces } = useSpaces();
  const { opening, show, close } = useOpening<Asked>();
  // The selected profile's, which is the only one with its actions out.
  const { adBlock, toggle: toggleAdBlock } = useAdBlock(selected);
  if (!profiles)
    return failed ? <LoadFailed message={strings.library.profiles.loadFailed} onRetry={reloadProfiles} /> : <Loading />;
  const shown = profiles.filter((profile) => matches(query, profile.name));
  if (shown.length === 0) return <Empty>{strings.library.profiles.noResults}</Empty>;
  return (
    <div className="flex flex-col gap-0.5">
      {shown.map((profile) => (
        <div key={profile.id} className="flex flex-col gap-0.5">
          <ListRow
            selected={profile.id === selected}
            aria-pressed={profile.id === selected}
            // Selected as the button goes down, as in a native list. Pressed
            // again, it is let go, and its actions with it.
            onPointerDown={(event) => event.button === 0 && onSelect(profile.id === selected ? null : profile.id)}
            tile={<ProfileTile name={profile.name} color={profile.color} />}
            title={profile.name}
            trailing={spaces && <SpaceCount count={spaces.filter((space) => space.profile === profile.id).length} />}
          />
          <AnimatePresence initial={false}>
            {/* Out once the ad blocker is read: they slide to the height they
                start with, and a row added on the way would be cut off. */}
            {profile.id === selected && adBlock !== undefined && (
              <RowActions
                key="actions"
                actions={[
                  {
                    label: strings.library.profiles.openInNewWindow,
                    icon: AppWindow,
                    onPress: () => openProfileWindow(profile.id)
                  },
                  {
                    label: strings.library.profiles.rename,
                    icon: Pencil,
                    onPress: () => show({ kind: "rename", profile })
                  },
                  // Left out while the profile has none.
                  ...(adBlock ? [adBlockAction(adBlock, toggleAdBlock)] : []),
                  {
                    label: strings.library.profiles.delete,
                    icon: Trash2,
                    danger: true,
                    onPress: () => show({ kind: "delete", profile })
                  }
                ]}
              />
            )}
          </AnimatePresence>
        </div>
      ))}
      {opening && <AskedDialog key={opening.key} value={opening.value} open={opening.open} onClose={close} />}
    </div>
  );
}

function AskedDialog({
  value: { kind, profile },
  open,
  onClose
}: {
  value: Asked;
  open: boolean;
  onClose: () => void;
}) {
  const Shown = kind === "rename" ? RenameDialog : DeleteDialog;
  return <Shown profile={profile} open={open} onOpenChange={(open) => !open && onClose()} />;
}

// Turns the profile's ad blocker on or off at once, saying which it is at its
// end.
function adBlockAction({ enabled, canChange }: AdBlock, onPress: () => void): RowAction {
  return {
    label: strings.library.profiles.adBlocker,
    icon: enabled ? ShieldCheck : ShieldOff,
    trailing: enabled ? strings.library.profiles.on : strings.library.profiles.off,
    disabled: !canChange,
    onPress
  };
}

// How many spaces the profile has, at the row's end.
function SpaceCount({ count }: { count: number }) {
  return (
    <Trailing>{count === 0 ? strings.library.profiles.noSpaces : strings.library.profiles.spaces({ count })}</Trailing>
  );
}

function ProfileTile({ name, color }: { name: string; color: string }) {
  return (
    <span
      className="grid size-9 place-items-center rounded-full text-ui font-semibold text-white"
      style={{ background: cssColor(color) }}
    >
      {name.trim()[0]?.toUpperCase()}
    </span>
  );
}
