// Shortcuts that work in any app, not only while Wren is in front, as ⌥⌘N
// opens a Mini Wren. Each platform takes the key from the system, so other
// apps no longer get it while it is kept.

use wren::ShortcutModifiers;

use super::current;

/// A shortcut that works in any app for as long as it is kept.
pub struct GlobalShortcut {
    // Kept for its drop, which gives the key back.
    _native: current::shortcut::GlobalShortcut,
}

impl GlobalShortcut {
    /// Takes `key` with `modifiers`, an entry of the shortcut list's, from
    /// every app, and calls `on_press` each time it is pressed. The key is
    /// the one that types its letter in the current layout, as the list's
    /// is. Wren does not come forward by itself: what `on_press` shows
    /// brings it. None if `key` is not a letter, a to z, if no modifiers are
    /// held, or if another app has it.
    pub fn new(
        key: &str,
        modifiers: ShortcutModifiers,
        on_press: impl Fn() + 'static,
    ) -> Option<GlobalShortcut> {
        let (letter, modifiers) = parse(key, modifiers)?;
        current::shortcut::GlobalShortcut::new(letter, modifiers, on_press)
            .map(|native| GlobalShortcut { _native: native })
    }
}

// Parses `key` with `modifiers` into a lowercase ASCII letter and non-empty
// modifiers. An uppercase letter adds `ShortcutModifiers::SHIFT`, as in the
// shortcut list. Rejects bare letters (no modifiers) so a global shortcut
// cannot hijack plain typing on any platform.
fn parse(key: &str, mut modifiers: ShortcutModifiers) -> Option<(char, ShortcutModifiers)> {
    let mut chars = key.chars();
    let letter = chars.next().filter(char::is_ascii_alphabetic)?;
    if chars.next().is_some() {
        return None;
    }
    if letter.is_ascii_uppercase() {
        modifiers |= ShortcutModifiers::SHIFT;
    }
    if modifiers.is_empty() {
        return None;
    }
    Some((letter.to_ascii_lowercase(), modifiers))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_letter_and_modifiers() {
        assert_eq!(
            parse("n", ShortcutModifiers::ALT | ShortcutModifiers::SHIFT),
            Some(('n', ShortcutModifiers::ALT | ShortcutModifiers::SHIFT))
        );
        assert_eq!(
            parse("N", ShortcutModifiers::PRIMARY),
            Some(('n', ShortcutModifiers::PRIMARY | ShortcutModifiers::SHIFT))
        );
        assert_eq!(
            parse("k", ShortcutModifiers::CONTROL),
            Some(('k', ShortcutModifiers::CONTROL))
        );
        assert_eq!(
            parse("N", ShortcutModifiers::empty()),
            Some(('n', ShortcutModifiers::SHIFT))
        );
    }

    #[test]
    fn rejects_bare_letters_and_non_letters() {
        assert_eq!(parse("n", ShortcutModifiers::empty()), None);
        assert_eq!(parse("1", ShortcutModifiers::ALT), None);
        assert_eq!(parse("ab", ShortcutModifiers::ALT), None);
        assert_eq!(parse("", ShortcutModifiers::ALT), None);
        assert_eq!(parse("é", ShortcutModifiers::ALT), None);
        assert!(GlobalShortcut::new("n", ShortcutModifiers::empty(), || {}).is_none());
    }
}
