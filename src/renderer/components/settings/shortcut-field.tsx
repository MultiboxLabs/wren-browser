// A shortcut in a settings row (group.tsx): its keys on a soft chip, one
// width for every shortcut so a column of them lines up, which a press sets
// recording. While it records, the chip shows the modifiers held, as the
// platform's own shortcut fields do. Then the next shortcut pressed is
// offered to the row, Delete offers none, and Esc, a press or the keyboard
// going elsewhere stops it.

import { type KeyboardEvent, useId, useState } from "react";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import type { Keys } from "@/ipc";
import { formatKeys, formatModifiers, keysOfEvent, modifiersOf } from "@/utils/shortcut";

// Esc and Delete do their own work only alone: held with a modifier, they
// are a shortcut to record.
const alone = (event: KeyboardEvent) => !event.metaKey && !event.ctrlKey && !event.altKey && !event.shiftKey;

export function ShortcutField({
  keys,
  onRecord,
  onStop,
  labelledBy,
  describedBy
}: {
  /** The keys it shows, or none. */
  keys: Keys | null;
  /** Offers keys pressed, or none for Delete. True takes them and stops recording, false keeps it recording. */
  onRecord: (keys: Keys | null) => boolean;
  /** Recording stopped, keys taken or not. */
  onStop?: () => void;
  /** The element that names it, by its ID: a row's. */
  labelledBy?: string;
  describedBy?: string;
}) {
  const value = useId();
  const [recording, setRecording] = useState(false);
  // The modifiers held while it records, as they are written.
  const [holding, setHolding] = useState("");
  const stop = () => {
    setRecording(false);
    setHolding("");
    onStop?.();
  };
  const offer = (next: Keys | null) => {
    if (onRecord(next)) stop();
  };

  const record = (event: KeyboardEvent) => {
    if (!recording) return;
    // Every key goes to the field while it records, the window's own too.
    event.preventDefault();
    event.stopPropagation();
    if (event.key === "Escape" && alone(event)) return stop();
    if ((event.key === "Backspace" || event.key === "Delete") && alone(event)) return offer(null);
    const next = keysOfEvent(event.nativeEvent);
    if (next) offer(next);
    else setHolding(formatModifiers(modifiersOf(event)));
  };

  return (
    <button
      type="button"
      // Its row's name, then its keys, as VoiceOver says a pop-up button's.
      aria-labelledby={labelledBy ? `${labelledBy} ${value}` : undefined}
      aria-describedby={describedBy}
      aria-pressed={recording}
      onClick={() => (recording ? stop() : setRecording(true))}
      onBlur={() => recording && stop()}
      onKeyDown={record}
      onKeyUp={(event) => recording && setHolding(formatModifiers(modifiersOf(event)))}
      className={cn(
        "settings-control settings-shortcut no-drag inline-flex w-18 shrink-0 items-center justify-center bg-(--settings-fill) px-0 tabular-nums",
        !recording && "hover:bg-(--settings-selection) active:opacity-60",
        !recording && !keys && "text-(--settings-label-2)"
      )}
    >
      {recording ? (
        <>
          <span id={value} className="sr-only">
            {strings.settings.shortcuts.typeShortcut}
          </span>
          <span aria-hidden>{holding}</span>
        </>
      ) : (
        <span id={value}>{keys ? formatKeys(keys) : strings.settings.shortcuts.none}</span>
      )}
    </button>
  );
}
