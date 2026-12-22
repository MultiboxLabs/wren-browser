// Shortcuts as the platform writes them, ⌘S on the Mac and Ctrl+S
// elsewhere, and as a key press makes them, as `Keys` (ipc/shortcuts.ts).

import type { Keys } from "@/ipc";
import { strings } from "@/strings";
import { isMac as onMac } from "./platform";

/** The modifiers held with a key. */
export type Modifiers = Omit<Keys, "key">;

/** What a key event holds of each modifier, as Wren Runtime's shortcut list names them. */
export function modifiersOf(
  event: Pick<KeyboardEvent, "metaKey" | "ctrlKey" | "altKey" | "shiftKey">,
  mac = onMac()
): Modifiers {
  return {
    primary: mac ? event.metaKey : event.ctrlKey,
    shift: event.shiftKey,
    alt: event.altKey,
    control: mac && event.ctrlKey
  };
}

// The names of the keys that print no character, as each platform writes them.
const MAC_NAMES: Record<string, string> = {
  ArrowUp: "↑",
  ArrowDown: "↓",
  ArrowLeft: "←",
  ArrowRight: "→",
  PageUp: "⇞",
  PageDown: "⇟",
  Tab: "⇥",
  Enter: "↩"
};
const OTHER_NAMES: Record<string, string> = {
  ArrowUp: "Up",
  ArrowDown: "Down",
  ArrowLeft: "Left",
  ArrowRight: "Right",
  PageUp: "Page Up",
  PageDown: "Page Down",
  Tab: "Tab",
  Enter: "Enter"
};

/** The modifiers held, as the platform writes them: "⌃⌥⇧⌘" on the Mac, in its menus' order, and "Ctrl+Alt+Shift" elsewhere. */
export const formatModifiers = (modifiers: Modifiers, mac = onMac()) =>
  modifierNames(modifiers, mac).join(mac ? "" : "+");

/** `keys` as the platform writes them: "⌃⌥⇧⌘T" on the Mac, and "Ctrl+Alt+Shift+T" elsewhere. */
export function formatKeys(keys: Keys, mac = onMac()) {
  const name = (mac ? MAC_NAMES : OTHER_NAMES)[keys.key] ?? keys.key.toUpperCase();
  return [...modifierNames(keys, mac), name].join(mac ? "" : "+");
}

/** A button's `label` with its command's `keys` after it, "Hide Sidebar (⌘S)", or alone while the command has none. */
export const withKeys = (label: string, keys: Keys | null | undefined, mac = onMac()) =>
  keys ? strings.common.shortcuts.labelWithKeys({ label, keys: formatKeys(keys, mac) }) : label;

function modifierNames({ primary, shift, alt, control }: Modifiers, mac = onMac()) {
  const names: [boolean | undefined, string][] = mac
    ? [
        [control, "⌃"],
        [alt, "⌥"],
        [shift, "⇧"],
        [primary, "⌘"]
      ]
    : [
        [primary || control, "Ctrl"],
        [alt, "Alt"],
        [shift, "Shift"]
      ];
  return names.filter(([held]) => held).map(([, name]) => name);
}

// The keys a shortcut can end in, by their codes, which hold still under ⌥
// and ⇧ as the characters they type don't.
const SYMBOLS: Record<string, string> = {
  Comma: ",",
  Period: ".",
  Slash: "/",
  Semicolon: ";",
  Quote: "'",
  BracketLeft: "[",
  BracketRight: "]",
  Backslash: "\\",
  Minus: "-",
  Equal: "=",
  Backquote: "`"
};
// The keys that print no character, each named as the platform writes it.
const NAMED = new Set(Object.keys(MAC_NAMES));

/** What each key types in the keyboard's layout, by its code, as `readLayout` read it last. */
let layout: ReadonlyMap<string, string> | undefined;

/**
 * Reads what the keyboard's layout types on macOS, where Wren Runtime matches
 * shortcut letters by layout (on AZERTY, KeyQ types "a"). On Windows, Wren
 * Runtime matches letters by US-layout physical key code (`WrenKeyboard.h`),
 * so layout remapping is skipped there.
 */
export function readLayout(mac = onMac()) {
  if (!mac) return;
  const keyboard = (navigator as { keyboard?: { getLayoutMap(): Promise<ReadonlyMap<string, string>> } }).keyboard;
  keyboard?.getLayoutMap().then(
    (map) => (layout = map),
    () => {}
  );
}

function keyOfCode(code: string, mac: boolean, layoutMap: ReadonlyMap<string, string> | undefined = layout) {
  if (/^Key[A-Z]$/.test(code)) {
    if (mac) {
      const typed = layoutMap?.get(code);
      if (typed && /^[a-z]$/.test(typed)) return typed;
    }
    return code.slice(3).toLowerCase();
  }
  if (/^Digit[0-9]$/.test(code)) return code.slice(5);
  if (/^F([1-9]|1[0-9]|2[0-4])$/.test(code) || NAMED.has(code)) return code;
  return SYMBOLS[code];
}

/**
 * The shortcut a key press makes, or none: for a modifier pressed alone, a
 * key no shortcut can end in, or a key pressed with no ⌘, ⌥ or ⌃, which
 * only types. A function key may be a shortcut alone.
 */
export function keysOfEvent(
  event: Pick<KeyboardEvent, "code" | "metaKey" | "ctrlKey" | "altKey" | "shiftKey">,
  mac = onMac(),
  layoutMap: ReadonlyMap<string, string> | undefined = layout
): Keys | undefined {
  const key = keyOfCode(event.code, mac, layoutMap);
  if (!key) return undefined;
  const keys: Keys = { key, ...modifiersOf(event, mac) };
  const types = !keys.primary && !keys.alt && !keys.control;
  return types && !/^F\d/.test(key) ? undefined : keys;
}
