// A shortcut in a settings row (pages/settings/group.tsx): its keys on a soft
// chip, one width for every shortcut so a column of them lines up, which a
// press sets recording (key-recorder.ts). The next shortcut pressed is
// offered to the row, which answers once it knows whether it may have it.

import { useId } from "react";
import type { Keys } from "@/ipc";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { formatKeys, formatModifiers } from "@/utils/shortcut";
import { useKeyRecorder } from "./key-recorder";

export function ShortcutField({
  keys,
  onRecord,
  onRecording,
  labelledBy,
  describedBy
}: {
  /** The keys it shows, or none. */
  keys: Keys | null;
  /** Offers keys pressed, or none for Delete. True takes them and stops recording, false keeps it recording. */
  onRecord: (keys: Keys | null) => Promise<boolean>;
  /** Recording started, or stopped, keys taken or not, or as the field went. */
  onRecording?: (on: boolean) => void;
  /** The element that names it, by its ID: a row's. */
  labelledBy?: string;
  describedBy?: string;
}) {
  const value = useId();
  const { recording, holding, start, stop, events } = useKeyRecorder({ onKeys: onRecord, onRecording });
  return (
    <button
      type="button"
      // Its row's name, then its keys, as VoiceOver says a pop-up button's.
      aria-labelledby={labelledBy ? `${labelledBy} ${value}` : undefined}
      aria-describedby={describedBy}
      aria-pressed={recording}
      onClick={recording ? stop : start}
      {...events}
      className={cn(
        "settings-control settings-shortcut no-drag inline-flex w-(--settings-shortcut-width) shrink-0 items-center justify-center bg-(--settings-fill) px-2 tabular-nums",
        !recording && "hover:bg-(--settings-selection) active:opacity-60",
        !recording && !keys && "text-(--settings-label-2)"
      )}
    >
      {recording ? (
        <>
          <span id={value} className="sr-only">
            {strings.settings.shortcuts.typeShortcut}
          </span>
          <span aria-hidden>{holding && formatModifiers(holding)}</span>
        </>
      ) : (
        <span id={value}>{keys ? formatKeys(keys) : strings.settings.shortcuts.none}</span>
      )}
    </button>
  );
}
