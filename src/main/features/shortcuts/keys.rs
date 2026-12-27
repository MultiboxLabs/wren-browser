// Keys as Wren Runtime takes them (WrenKeyboard.h): the modifiers it holds
// them with, one form to compare two in, as it matches them, and the keys
// a command may have. A key it can't name would have it refuse the whole
// list, so the commands' keys are checked here before list.rs sets them.

use wren::ShortcutModifiers as Held;

use super::Platform;
use crate::db::Keys;

/// The symbols a US layout types with ⇧, each with the key that types it,
/// as Wren Runtime reads "+" as ⇧ and "=".
const SHIFTED: [(char, char); 21] = [
    ('!', '1'),
    ('@', '2'),
    ('#', '3'),
    ('$', '4'),
    ('%', '5'),
    ('^', '6'),
    ('&', '7'),
    ('*', '8'),
    ('(', '9'),
    (')', '0'),
    ('_', '-'),
    ('+', '='),
    ('{', '['),
    ('}', ']'),
    ('|', '\\'),
    (':', ';'),
    ('"', '\''),
    ('<', ','),
    ('>', '.'),
    ('?', '/'),
    ('~', '`'),
];

/// The digits 1 to 9, which the favourites' and the spaces' keys hold.
pub const DIGITS: [&str; 9] = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];

/// The keys that print no character a command may have, as a page's
/// `KeyboardEvent.key` names them, besides the function keys.
const NAMED: [&str; 8] = [
    "ArrowUp",
    "ArrowDown",
    "ArrowLeft",
    "ArrowRight",
    "PageUp",
    "PageDown",
    "Tab",
    "Enter",
];

/// `keys` in `platform`'s canonical modifier form: on Windows, `control` and
/// `primary` are both Ctrl, so `control` collapses into `primary`.
pub fn normalize(keys: &Keys, platform: Platform) -> Keys {
    match platform {
        Platform::Mac => keys.clone(),
        Platform::Windows => Keys {
            key: keys.key.clone(),
            primary: keys.primary || keys.control,
            shift: keys.shift,
            alt: keys.alt,
            control: false,
        },
    }
}

fn canonical_modifiers(held: Held, platform: Platform) -> Held {
    match platform {
        Platform::Mac => held,
        Platform::Windows => {
            if held.contains(Held::CONTROL) {
                Held::from_bits_retain(held.bits() & !Held::CONTROL.bits()) | Held::PRIMARY
            } else {
                held
            }
        }
    }
}

/// The modifiers `keys` holds, as Wren Runtime's list has them on `platform`.
pub fn modifiers(keys: &Keys, platform: Platform) -> Held {
    let keys = normalize(keys, platform);
    [
        (keys.primary, Held::PRIMARY),
        (keys.shift, Held::SHIFT),
        (keys.alt, Held::ALT),
        (keys.control, Held::CONTROL),
    ]
    .into_iter()
    .filter(|(held, _)| *held)
    .fold(Held::empty(), |all, (_, modifier)| all | modifier)
}

/// Whether `a` and `b` are the same press on `platform`.
pub fn same(a: &Keys, b: &Keys, platform: Platform) -> bool {
    pressed(&a.key, modifiers(a, platform), platform)
        == pressed(&b.key, modifiers(b, platform), platform)
}

/// `key` held with `held` in one form on `platform`: an upper-case letter is
/// its letter with ⇧, a symbol a US layout types with ⇧ is its key with ⇧,
/// and on Windows `CONTROL` collapses into `PRIMARY`, as Wren Runtime matches
/// them. Two entries for one press have one form.
pub fn pressed(key: &str, held: Held, platform: Platform) -> (String, Held) {
    let held = canonical_modifiers(held, platform);
    let Some(only) = one_character(key) else {
        return (key.to_owned(), held);
    };
    let unshifted = if only.is_ascii_uppercase() {
        Some(only.to_ascii_lowercase())
    } else {
        SHIFTED
            .iter()
            .find(|(shifted, _)| *shifted == only)
            .map(|(_, unshifted)| *unshifted)
    };
    match unshifted {
        Some(unshifted) => (unshifted.to_string(), held | Held::SHIFT),
        None => (key.to_owned(), held),
    }
}

/// Whether `keys` may be a command's: a key Wren Runtime names, held with
/// ⌘, ⌥ or ⌃, or a function key, which may be one alone. Without one of
/// those a key only types.
pub fn is_shortcut(keys: &Keys) -> bool {
    let function = is_function_key(&keys.key);
    (function || is_typed(&keys.key) || NAMED.contains(&&*keys.key))
        && (function || keys.primary || keys.alt || keys.control)
}

// A letter, a digit or a symbol a US layout has a key for, in lower case
// or typed with ⇧.
fn is_typed(key: &str) -> bool {
    one_character(key).is_some_and(|only| {
        only.is_ascii_alphanumeric()
            || SHIFTED
                .iter()
                .any(|(shifted, unshifted)| only == *shifted || only == *unshifted)
    })
}

// F1 to F24, written as a page's `KeyboardEvent.key` writes them, with no
// 0 before the number.
fn is_function_key(key: &str) -> bool {
    key.strip_prefix('F')
        .filter(|number| !number.starts_with('0'))
        .and_then(|number| number.parse::<u8>().ok())
        .is_some_and(|number| (1..=24).contains(&number))
}

// `key`'s character, if it is one, as a letter, a digit or a symbol is.
fn one_character(key: &str) -> Option<char> {
    let mut chars = key.chars();
    match (chars.next(), chars.next()) {
        (Some(only), None) => Some(only),
        _ => None,
    }
}

const MAC_RESERVED: &[Keys] = &[
    // Quit.
    Keys::new("q").primary(),
    // Undo, Redo, Cut, Copy, Paste, Paste and Match Style, Select All.
    Keys::new("z").primary(),
    Keys::new("z").shift().primary(),
    Keys::new("x").primary(),
    Keys::new("c").primary(),
    Keys::new("v").primary(),
    Keys::new("v").alt().shift().primary(),
    Keys::new("a").primary(),
    // Hide, Hide Others, Minimise, Enter Full Screen.
    Keys::new("h").primary(),
    Keys::new("h").alt().primary(),
    Keys::new("m").primary(),
    Keys::new("f").control().primary(),
];

const WINDOWS_RESERVED: &[Keys] = &[
    // Undo, Redo, Cut, Copy, Paste, Paste and Match Style, Select All.
    Keys::new("z").primary(),
    Keys::new("z").shift().primary(),
    Keys::new("y").primary(),
    Keys::new("x").primary(),
    Keys::new("c").primary(),
    Keys::new("v").primary(),
    Keys::new("v").shift().primary(),
    Keys::new("a").primary(),
    // Close window, Enter Full Screen.
    Keys::new("F4").alt(),
    Keys::new("F11"),
];

/// Whether Wren keeps `keys` for itself on `platform`, so no command may
/// take them: `Primary+1` to `Primary+9`, the favourites' (list.rs); and the
/// platform's own system and editing keys, which an entry for the same key
/// would take from them.
pub fn is_reserved(keys: &Keys, platform: Platform) -> bool {
    reserved(platform).any(|reserved| same(&reserved, keys, platform))
}

fn reserved(platform: Platform) -> impl Iterator<Item = Keys> {
    let system = match platform {
        Platform::Mac => MAC_RESERVED,
        Platform::Windows => WINDOWS_RESERVED,
    };
    let favourites = DIGITS.map(|digit| Keys::new(digit).primary());
    system.iter().cloned().chain(favourites)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shifted_symbol_is_its_key_with_shift() {
        for platform in Platform::ALL {
            assert!(same(
                &Keys::new("+").primary(),
                &Keys::new("=").shift().primary(),
                platform,
            ));
            assert!(same(
                &Keys::new("T").primary(),
                &Keys::new("t").shift().primary(),
                platform,
            ));
            assert!(!same(
                &Keys::new("+").primary(),
                &Keys::new("=").primary(),
                platform,
            ));
        }
    }

    #[test]
    fn windows_collapses_control_into_primary() {
        assert_eq!(
            normalize(&Keys::new("1").control(), Platform::Windows),
            Keys::new("1").primary()
        );
        assert_eq!(
            normalize(&Keys::new("1").control(), Platform::Mac),
            Keys::new("1").control()
        );
        assert!(same(
            &Keys::new("1").control(),
            &Keys::new("1").primary(),
            Platform::Windows,
        ));
        assert!(!same(
            &Keys::new("1").control(),
            &Keys::new("1").primary(),
            Platform::Mac,
        ));
        assert_eq!(
            modifiers(&Keys::new("1").control(), Platform::Windows),
            Held::PRIMARY
        );
        assert_eq!(
            modifiers(&Keys::new("1").control().primary(), Platform::Windows),
            Held::PRIMARY
        );
        assert_eq!(
            modifiers(&Keys::new("1").control(), Platform::Mac),
            Held::CONTROL
        );
        assert_eq!(
            pressed("1", Held::CONTROL, Platform::Windows),
            pressed("1", Held::PRIMARY, Platform::Windows)
        );
        assert_ne!(
            pressed("1", Held::CONTROL, Platform::Mac),
            pressed("1", Held::PRIMARY, Platform::Mac)
        );
        assert!(is_reserved(&Keys::new("1").control(), Platform::Windows));
        assert!(!is_reserved(&Keys::new("1").control(), Platform::Mac));
    }

    #[test]
    fn a_shortcut_needs_a_modifier_but_a_function_key() {
        assert!(is_shortcut(&Keys::new("k").primary()));
        assert!(is_shortcut(&Keys::new("ArrowUp").alt()));
        assert!(is_shortcut(&Keys::new("PageDown").primary()));
        assert!(!is_shortcut(&Keys::new("PageDown")));
        assert!(is_shortcut(&Keys::new("F1")));
        assert!(is_shortcut(&Keys::new("F5")));
        assert!(is_shortcut(&Keys::new("F12")));
        assert!(is_shortcut(&Keys::new("F19").shift()));
        assert!(is_shortcut(&Keys::new("F20")));
        assert!(is_shortcut(&Keys::new("F24")));
        assert!(!is_shortcut(&Keys::new("k")));
        assert!(!is_shortcut(&Keys::new("k").shift()));
        assert!(!is_shortcut(&Keys::new("F0")));
        assert!(!is_shortcut(&Keys::new("F05")));
        assert!(!is_shortcut(&Keys::new("F25")));
        assert!(!is_shortcut(&Keys::new("Escape").primary()));
        assert!(!is_shortcut(&Keys::new("é").primary()));
    }

    #[test]
    fn the_systems_keys_are_reserved() {
        // macOS keeps Quit, editing, window and full-screen keys plus favourites.
        assert!(is_reserved(&Keys::new("q").primary(), Platform::Mac));
        assert!(is_reserved(&Keys::new("V").alt().primary(), Platform::Mac));
        assert!(is_reserved(&Keys::new("h").primary(), Platform::Mac));
        assert!(is_reserved(&Keys::new("h").alt().primary(), Platform::Mac));
        assert!(is_reserved(&Keys::new("m").primary(), Platform::Mac));
        assert!(is_reserved(
            &Keys::new("f").control().primary(),
            Platform::Mac
        ));
        assert!(is_reserved(&Keys::new("4").primary(), Platform::Mac));
        assert!(!is_reserved(&Keys::new("y").primary(), Platform::Mac));
        assert!(!is_reserved(&Keys::new("F4").alt(), Platform::Mac));
        assert!(!is_reserved(&Keys::new("F11"), Platform::Mac));
        assert!(!is_reserved(&Keys::new("0").primary(), Platform::Mac));

        // Windows keeps editing keys (including Ctrl+Y), Alt+F4, F11 and
        // favourites, without reserving Ctrl+Q, Ctrl+H, Ctrl+M or Ctrl+F.
        assert!(is_reserved(&Keys::new("z").primary(), Platform::Windows));
        assert!(is_reserved(
            &Keys::new("z").shift().primary(),
            Platform::Windows
        ));
        assert!(is_reserved(&Keys::new("y").primary(), Platform::Windows));
        assert!(is_reserved(&Keys::new("x").primary(), Platform::Windows));
        assert!(is_reserved(&Keys::new("c").primary(), Platform::Windows));
        assert!(is_reserved(&Keys::new("v").primary(), Platform::Windows));
        assert!(is_reserved(
            &Keys::new("v").shift().primary(),
            Platform::Windows
        ));
        assert!(is_reserved(&Keys::new("a").primary(), Platform::Windows));
        assert!(is_reserved(&Keys::new("F4").alt(), Platform::Windows));
        assert!(is_reserved(&Keys::new("F11"), Platform::Windows));
        assert!(is_reserved(&Keys::new("4").primary(), Platform::Windows));
        assert!(!is_reserved(&Keys::new("q").primary(), Platform::Windows));
        assert!(!is_reserved(&Keys::new("h").primary(), Platform::Windows));
        assert!(!is_reserved(&Keys::new("m").primary(), Platform::Windows));
        assert!(!is_reserved(&Keys::new("f").primary(), Platform::Windows));
        assert!(!is_reserved(&Keys::new("f").control(), Platform::Windows));
        assert!(!is_reserved(&Keys::new("0").primary(), Platform::Windows));
        assert!(!is_reserved(&Keys::new("1").alt(), Platform::Windows));
    }
}
