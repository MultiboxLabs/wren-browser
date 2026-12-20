// Recording a shortcut from the keyboard, for the controls that take one: a
// row's shortcut field (shortcut-field.tsx) and the Shortcuts pane's search
// by key (shortcut-search.tsx). While a control records, every key goes to
// it, the modifiers held show as they are written, as the platform's own
// shortcut fields do, and the next shortcut pressed is offered. Esc alone
// stops it, and Delete alone offers none. The main process hears that it
// records, so that no shortcut runs meanwhile: ⌘W would close the window.

import { type KeyboardEvent, useEffect, useEffectEvent, useRef, useState } from "react";
import { hasApp, type Keys, shortcuts } from "@/ipc";
import { keysOfEvent, type Modifiers, modifiersOf, readLayout } from "@/utils/shortcut";
import { logFailure } from "@/utils/log";

// Esc and Delete do their own work only alone: held with a modifier, they
// are a shortcut to record.
const alone = (event: KeyboardEvent) => !event.metaKey && !event.ctrlKey && !event.altKey && !event.shiftKey;

// The modifiers an event holds, or none.
function heldIn(event: KeyboardEvent): Modifiers | null {
  const modifiers = modifiersOf(event);
  return Object.values(modifiers).some(Boolean) ? modifiers : null;
}

/**
 * A recorder for a control. `onKeys` is offered each shortcut pressed, or
 * none for Delete, and answers whether to stop: true takes them, false
 * keeps it recording. The next is offered once it has answered.
 * `onHolding` hears the modifiers held change, as `holding` does.
 * `onRecording` hears it start and stop, or go as the control does. Give
 * the control `events`, and call `start` to record.
 */
export function useKeyRecorder({
  onKeys,
  onHolding,
  onRecording
}: {
  onKeys: (keys: Keys | null) => Promise<boolean> | boolean;
  onHolding?: (modifiers: Modifiers | null) => void;
  onRecording?: (on: boolean) => void;
}) {
  const [recording, setRecording] = useState(false);
  // The modifiers held while it records, from the first pressed until a
  // shortcut is offered or they are let go.
  const [holding, setHolding] = useState<Modifiers | null>(null);
  const hold = (modifiers: Modifiers | null) => {
    setHolding(modifiers);
    onHolding?.(modifiers);
  };
  // A shortcut offered whose answer hasn't come, which the next waits for.
  const offering = useRef(false);
  const announce = useEffectEvent((on: boolean) => {
    if (hasApp) shortcuts.setRecording(on).catch(logFailure);
    onRecording?.(on);
  });
  useEffect(() => {
    if (!recording) return;
    announce(true);
    readLayout();
    return () => announce(false);
  }, [recording]);

  const stop = () => {
    setRecording(false);
    hold(null);
  };
  const offer = (keys: Keys | null) => {
    if (offering.current) return;
    offering.current = true;
    hold(null);
    Promise.resolve(onKeys(keys))
      .then((taken) => taken && stop())
      .finally(() => (offering.current = false));
  };

  const events = {
    onKeyDown: (event: KeyboardEvent) => {
      if (!recording) return;
      // Every key goes to the control while it records, the window's own too.
      event.preventDefault();
      event.stopPropagation();
      if (event.key === "Escape" && alone(event)) return stop();
      if ((event.key === "Backspace" || event.key === "Delete") && alone(event)) return offer(null);
      const keys = keysOfEvent(event.nativeEvent);
      if (keys) offer(keys);
      else hold(heldIn(event));
    },
    // Letting go of the key of a shortcut offered leaves its modifiers held,
    // which show only once a modifier is pressed again.
    onKeyUp: (event: KeyboardEvent) => {
      if (recording && holding) hold(heldIn(event));
    },
    // The keyboard going elsewhere stops it.
    onBlur: () => {
      if (recording) stop();
    }
  };
  return { recording, holding, start: () => setRecording(true), stop, events };
}
