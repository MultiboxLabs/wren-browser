import { describe, expect, test } from "bun:test";
import { formatKeys, formatModifiers, keysOfEvent, modifiersOf, withKeys } from "./shortcut";

const mods = (overrides: Partial<{ metaKey: boolean; ctrlKey: boolean; altKey: boolean; shiftKey: boolean }> = {}) => ({
  metaKey: false,
  ctrlKey: false,
  altKey: false,
  shiftKey: false,
  ...overrides
});

describe("modifiersOf", () => {
  test("maps macOS Meta to primary and Ctrl to control", () => {
    expect(modifiersOf(mods({ metaKey: true, ctrlKey: true, altKey: true, shiftKey: true }), true)).toEqual({
      primary: true,
      shift: true,
      alt: true,
      control: true
    });
    expect(modifiersOf(mods({ ctrlKey: true }), true)).toEqual({
      primary: false,
      shift: false,
      alt: false,
      control: true
    });
  });

  test("maps non-macOS Ctrl to primary and keeps control false", () => {
    expect(modifiersOf(mods({ ctrlKey: true, shiftKey: true }), false)).toEqual({
      primary: true,
      shift: true,
      alt: false,
      control: false
    });
    expect(modifiersOf(mods({ metaKey: true }), false)).toEqual({
      primary: false,
      shift: false,
      alt: false,
      control: false
    });
  });
});

describe("formatModifiers & formatKeys", () => {
  test("formats macOS modifiers in menu order without separators", () => {
    expect(formatModifiers({ primary: true, shift: true, alt: true, control: true }, true)).toBe("⌃⌥⇧⌘");
    expect(formatKeys({ key: "t", primary: true, shift: true, alt: false, control: false }, true)).toBe("⇧⌘T");
    expect(formatKeys({ key: "ArrowLeft", primary: true, shift: false, alt: false, control: false }, true)).toBe("⌘←");
    expect(formatKeys({ key: "Tab", primary: false, shift: true, alt: false, control: true }, true)).toBe("⌃⇧⇥");
    expect(formatKeys({ key: "Enter", primary: true, shift: false, alt: false, control: false }, true)).toBe("⌘↩");
  });

  test("formats non-macOS modifiers with + separators and readable key names", () => {
    expect(formatModifiers({ primary: true, shift: true, alt: true, control: true }, false)).toBe("Ctrl+Alt+Shift");
    expect(formatModifiers({ primary: false, shift: false, alt: false, control: true }, false)).toBe("Ctrl");
    expect(formatKeys({ key: "t", primary: true, shift: true, alt: false, control: false }, false)).toBe(
      "Ctrl+Shift+T"
    );
    expect(formatKeys({ key: "1", primary: false, shift: false, alt: false, control: true }, false)).toBe("Ctrl+1");
    expect(formatKeys({ key: "1", primary: false, shift: false, alt: true, control: false }, false)).toBe("Alt+1");
    expect(formatKeys({ key: "ArrowUp", primary: false, shift: false, alt: true, control: false }, false)).toBe(
      "Alt+Up"
    );
    expect(formatKeys({ key: "ArrowLeft", primary: false, shift: false, alt: true, control: false }, false)).toBe(
      "Alt+Left"
    );
    expect(formatKeys({ key: "n", primary: false, shift: true, alt: true, control: false }, false)).toBe("Alt+Shift+N");
    expect(formatKeys({ key: "Enter", primary: true, shift: false, alt: false, control: false }, false)).toBe(
      "Ctrl+Enter"
    );
    expect(formatKeys({ key: "PageDown", primary: true, shift: false, alt: false, control: false }, false)).toBe(
      "Ctrl+Page Down"
    );
    expect(formatKeys({ key: "F12", primary: false, shift: false, alt: false, control: false }, false)).toBe("F12");
    expect(formatKeys({ key: "F24", primary: true, shift: false, alt: false, control: false }, false)).toBe("Ctrl+F24");
  });

  test("withKeys appends formatted shortcut or returns plain label when nullish", () => {
    expect(withKeys("Hide Sidebar", null, true)).toBe("Hide Sidebar");
    expect(withKeys("Hide Sidebar", undefined, true)).toBe("Hide Sidebar");
    expect(withKeys("Hide Sidebar", { key: "s", primary: true, shift: false, alt: false, control: false }, true)).toBe(
      "Hide Sidebar (⌘S)"
    );
    expect(withKeys("Hide Sidebar", { key: "s", primary: true, shift: false, alt: false, control: false }, false)).toBe(
      "Hide Sidebar (Ctrl+S)"
    );
  });
});

describe("keysOfEvent", () => {
  test("accepts letters, digits, symbols, and named keys with primary/alt/control", () => {
    expect(keysOfEvent({ code: "KeyS", ...mods({ metaKey: true }) }, true)).toEqual({
      key: "s",
      primary: true,
      shift: false,
      alt: false,
      control: false
    });
    expect(keysOfEvent({ code: "Digit5", ...mods({ metaKey: true }) }, true)).toEqual({
      key: "5",
      primary: true,
      shift: false,
      alt: false,
      control: false
    });
    expect(keysOfEvent({ code: "BracketLeft", ...mods({ metaKey: true, shiftKey: true }) }, true)).toEqual({
      key: "[",
      primary: true,
      shift: true,
      alt: false,
      control: false
    });
    expect(keysOfEvent({ code: "Tab", ...mods({ ctrlKey: true }) }, true)).toEqual({
      key: "Tab",
      primary: false,
      shift: false,
      alt: false,
      control: true
    });
  });

  test("records Windows shortcuts with Ctrl as primary and rejects bare Meta", () => {
    expect(keysOfEvent({ code: "KeyH", ...mods({ ctrlKey: true }) }, false)).toEqual({
      key: "h",
      primary: true,
      shift: false,
      alt: false,
      control: false
    });
    expect(keysOfEvent({ code: "Digit1", ...mods({ altKey: true }) }, false)).toEqual({
      key: "1",
      primary: false,
      shift: false,
      alt: true,
      control: false
    });
    expect(keysOfEvent({ code: "KeyI", ...mods({ ctrlKey: true, shiftKey: true }) }, false)).toEqual({
      key: "i",
      primary: true,
      shift: true,
      alt: false,
      control: false
    });
    expect(keysOfEvent({ code: "KeyS", ...mods({ metaKey: true }) }, false)).toBeUndefined();
  });

  test("uses keyboard layout letters on macOS and physical US key codes on Windows", () => {
    const azerty = new Map<string, string>([
      ["KeyQ", "a"],
      ["KeyW", "z"],
      ["KeyA", "q"]
    ]);
    expect(keysOfEvent({ code: "KeyQ", ...mods({ metaKey: true }) }, true, azerty)).toEqual({
      key: "a",
      primary: true,
      shift: false,
      alt: false,
      control: false
    });
    expect(keysOfEvent({ code: "KeyQ", ...mods({ ctrlKey: true }) }, false, azerty)).toEqual({
      key: "q",
      primary: true,
      shift: false,
      alt: false,
      control: false
    });
    expect(keysOfEvent({ code: "KeyW", ...mods({ ctrlKey: true }) }, false, azerty)).toEqual({
      key: "w",
      primary: true,
      shift: false,
      alt: false,
      control: false
    });
  });

  test("allows F1 through F24 without modifiers, rejects typing keys and unknown codes", () => {
    expect(keysOfEvent({ code: "F1", ...mods() }, true)).toEqual({
      key: "F1",
      primary: false,
      shift: false,
      alt: false,
      control: false
    });
    expect(keysOfEvent({ code: "F12", ...mods() }, false)).toEqual({
      key: "F12",
      primary: false,
      shift: false,
      alt: false,
      control: false
    });
    expect(keysOfEvent({ code: "F20", ...mods() }, true)).toEqual({
      key: "F20",
      primary: false,
      shift: false,
      alt: false,
      control: false
    });
    expect(keysOfEvent({ code: "F24", ...mods() }, false)).toEqual({
      key: "F24",
      primary: false,
      shift: false,
      alt: false,
      control: false
    });
    // Bare letter or Shift+letter only types text.
    expect(keysOfEvent({ code: "KeyA", ...mods() }, true)).toBeUndefined();
    expect(keysOfEvent({ code: "KeyA", ...mods({ shiftKey: true }) }, true)).toBeUndefined();
    // Standalone modifier or unsupported key code.
    expect(keysOfEvent({ code: "MetaLeft", ...mods({ metaKey: true }) }, true)).toBeUndefined();
    expect(keysOfEvent({ code: "Space", ...mods({ metaKey: true }) }, true)).toBeUndefined();
    expect(keysOfEvent({ code: "F0", ...mods() }, true)).toBeUndefined();
    expect(keysOfEvent({ code: "F25", ...mods() }, true)).toBeUndefined();
  });
});
