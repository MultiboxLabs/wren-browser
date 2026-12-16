// The Shortcuts pane's search, a title bar's search (header-search.tsx). It
// searches by name as typed into, or, with the keyboard button at its end
// on, by key: while it has the keyboard, it records the shortcuts pressed
// (key-recorder.ts), each in place of the last, and while modifiers are
// held, searches for the shortcuts that hold them. Esc stops it recording.
// Esc again, a click on it once it has the keyboard, or the button, goes
// back to names.

import { Keyboard } from "lucide-react";
import { useEffect, useRef } from "react";
import type { Keys } from "@/ipc";
import { strings } from "@/strings";
import { cn } from "@/utils/cn";
import { formatKeys, formatModifiers, type Modifiers } from "@/utils/shortcut";
import { HeaderSearch, HeaderSearchButton } from "./header-search";
import { useKeyRecorder } from "./key-recorder";

/**
 * What the pane searches for: text in the commands' names, or by key, the
 * modifiers held, or else the shortcut pressed last, none until one is.
 */
export type ShortcutQuery = { by: "name"; text: string } | { by: "key"; keys: Keys | null; holding: Modifiers | null };

export const NO_QUERY: ShortcutQuery = { by: "name", text: "" };

const NO_KEY_QUERY: ShortcutQuery = { by: "key", keys: null, holding: null };

export function ShortcutSearch({
  query,
  onChange
}: {
  query: ShortcutQuery;
  onChange: (query: ShortcutQuery) => void;
}) {
  const byKey = query.by === "key";
  return (
    <HeaderSearch
      label={strings.settings.shortcuts.search}
      active={byKey || query.text !== ""}
      // A name typed is cleared by the button in the keyboard's place. A key
      // searched for goes by the keyboard button, still there, pressed.
      onClear={byKey ? undefined : () => onChange(NO_QUERY)}
      accessory={
        <HeaderSearchButton
          icon={Keyboard}
          label={strings.settings.shortcuts.searchByKey}
          pressed={byKey}
          onClick={() => onChange(byKey ? NO_QUERY : NO_KEY_QUERY)}
        />
      }
    >
      {query.by === "key" ? (
        <KeyQuery
          keys={query.keys}
          onKeys={(keys) => onChange({ by: "key", keys, holding: null })}
          onHolding={(holding) => onChange({ ...query, holding })}
          onLeave={() => onChange(NO_QUERY)}
        />
      ) : (
        <NameQuery text={query.text} onText={(text) => onChange({ by: "name", text })} />
      )}
    </HeaderSearch>
  );
}

// The text field, which takes the keyboard as it shows: as the search
// opens, or back from searching by key. Esc empties it.
function NameQuery({ text, onText }: { text: string; onText: (text: string) => void }) {
  return (
    <input
      type="search"
      autoFocus
      value={text}
      onChange={(event) => onText(event.target.value)}
      onKeyDown={(event) => {
        if (event.key === "Escape" && text) {
          event.preventDefault();
          onText("");
        }
      }}
      placeholder={strings.settings.shortcuts.searchPlaceholder}
      aria-label={strings.settings.shortcuts.search}
      spellCheck={false}
      // Without the search field's own look, whose padding sets its text off
      // the middle of the capsule, or its own clear button: the search's is
      // in the keyboard button's place.
      className="min-w-0 flex-1 appearance-none self-stretch bg-transparent p-0 text-(--settings-label) outline-none placeholder:text-(--settings-label-2) [&::-webkit-search-cancel-button]:hidden [&::-webkit-search-decoration]:hidden"
    />
  );
}

// The key searched for, which records while it has the keyboard: from the
// moment it shows, and as the keyboard comes back to it, such as on a
// click. A click while it already has it, or Esc while it doesn't record,
// goes back to names. It is named by what it
// shows: the modifiers held, the key, or Type Shortcut.
function KeyQuery({
  keys,
  onKeys,
  onHolding,
  onLeave
}: {
  keys: Keys | null;
  onKeys: (keys: Keys | null) => void;
  onHolding: (modifiers: Modifiers | null) => void;
  onLeave: () => void;
}) {
  const ref = useRef<HTMLButtonElement>(null);
  const { recording, holding, start, events } = useKeyRecorder({
    // Each key pressed is searched for, and it goes on recording.
    onKeys: (pressed) => {
      onKeys(pressed);
      return false;
    },
    onHolding
  });
  useEffect(() => ref.current?.focus(), []);
  // Whether it had the keyboard as the click that is coming began. One from
  // a key (`detail` 0) comes while it has it.
  const hadFocus = useRef(false);
  const shown = (holding && formatModifiers(holding)) || (keys && formatKeys(keys));
  return (
    <button
      ref={ref}
      type="button"
      onFocus={start}
      onPointerDown={(event) => (hadFocus.current = document.activeElement === event.currentTarget)}
      onClick={(event) => (event.detail === 0 || hadFocus.current) && onLeave()}
      {...events}
      onKeyDown={(event) => {
        if (!recording && event.key === "Escape") {
          // Handled here, so the search doesn't close on it too.
          event.preventDefault();
          onLeave();
        } else events.onKeyDown(event);
      }}
      className={cn(
        "min-w-0 flex-1 self-stretch truncate text-left outline-none tabular-nums",
        shown ? "text-(--settings-label)" : "text-(--settings-label-2)"
      )}
    >
      {shown || strings.settings.shortcuts.typeShortcut}
    </button>
  );
}
