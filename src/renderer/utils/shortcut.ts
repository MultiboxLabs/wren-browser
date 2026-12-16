// Shortcuts as the platform writes them, ⌘S on the Mac and Ctrl+S
// elsewhere, and as a key press makes them. `Keys` holds one as Wren
// Runtime's shortcut list does (WrenKeyboard.h).

const onMac = () => document.documentElement.dataset.platform === "mac";

/** A shortcut of ⌘ and `key` as the platform writes it, for a button's label: "⌘S" on the Mac, "Ctrl+S" elsewhere. */
export const shortcut = (key: string) => (onMac() ? `⌘${key}` : `Ctrl+${key}`);

/** The modifiers held with a key: `primary` is ⌘ on the Mac and Ctrl elsewhere, and `control` the Mac's ⌃. */
export type Modifiers = { primary?: boolean; shift?: boolean; alt?: boolean; control?: boolean };

/** A key and the modifiers held with it. `key` is a letter or a symbol in lower case, or a key's name, such as "ArrowUp" or "F5". */
export type Keys = Modifiers & { key: string };

/** What a key event holds of each modifier, as Wren Runtime's shortcut list names them. */
export function modifiersOf(event: Pick<KeyboardEvent, "metaKey" | "ctrlKey" | "altKey" | "shiftKey">): Modifiers {
  const mac = onMac();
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
  Tab: "⇥",
  Enter: "↩",
  Space: "Space"
};
const OTHER_NAMES: Record<string, string> = {
  ArrowUp: "Up",
  ArrowDown: "Down",
  ArrowLeft: "Left",
  ArrowRight: "Right",
  Tab: "Tab",
  Enter: "Enter",
  Space: "Space"
};

/** The modifiers held, as the platform writes them: "⌃⌥⇧⌘" on the Mac, in its menus' order, and "Ctrl+Alt+Shift" elsewhere. */
export const formatModifiers = (modifiers: Modifiers) => modifierNames(modifiers).join(onMac() ? "" : "+");

/** `keys` as the platform writes them: "⌃⌥⇧⌘T" on the Mac, and "Ctrl+Alt+Shift+T" elsewhere. */
export function formatKeys(keys: Keys) {
  const mac = onMac();
  const name = (mac ? MAC_NAMES : OTHER_NAMES)[keys.key] ?? keys.key.toUpperCase();
  return [...modifierNames(keys), name].join(mac ? "" : "+");
}

function modifierNames({ primary, shift, alt, control }: Modifiers) {
  const names: [boolean | undefined, string][] = onMac()
    ? [
        [control, "⌃"],
        [alt, "⌥"],
        [shift, "⇧"],
        [primary, "⌘"]
      ]
    : [
        [primary, "Ctrl"],
        [alt, "Alt"],
        [shift, "Shift"]
      ];
  return names.filter(([held]) => held).map(([, name]) => name);
}

/** Whether `a` and `b` are the same shortcut. */
export const sameKeys = (a: Keys, b: Keys) =>
  a.key === b.key &&
  !!a.primary === !!b.primary &&
  !!a.shift === !!b.shift &&
  !!a.alt === !!b.alt &&
  !!a.control === !!b.control;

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
const NAMED = new Set(["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight", "Tab", "Enter", "Space"]);

function keyOfCode(code: string) {
  if (/^Key[A-Z]$/.test(code)) return code.slice(3).toLowerCase();
  if (/^Digit[0-9]$/.test(code)) return code.slice(5);
  if (/^F([1-9]|1[0-9])$/.test(code) || NAMED.has(code)) return code;
  return SYMBOLS[code];
}

/**
 * The shortcut a key press makes, or none: for a modifier pressed alone, a
 * key no shortcut can end in, or a key pressed with no ⌘, ⌥ or ⌃, which
 * only types. A function key may be a shortcut alone.
 */
export function keysOfEvent(event: KeyboardEvent): Keys | undefined {
  const key = keyOfCode(event.code);
  if (!key) return undefined;
  const keys: Keys = { key, ...modifiersOf(event) };
  const types = !keys.primary && !keys.alt && !keys.control;
  return types && !/^F\d/.test(key) ? undefined : keys;
}
