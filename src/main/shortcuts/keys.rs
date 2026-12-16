// Keys as Wren Runtime takes them (WrenKeyboard.h): the modifiers it holds
// them with, one form to compare two in, as it matches them, and the keys
// a command may have. A key it can't name would have it refuse the whole
// list, so the commands' keys are checked here before list.rs sets them.

use wren::ShortcutModifiers as Held;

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
const NAMED: [&str; 6] = [
    "ArrowUp",
    "ArrowDown",
    "ArrowLeft",
    "ArrowRight",
    "Tab",
    "Enter",
];

/// The modifiers `keys` holds, as Wren Runtime's list has them.
pub fn modifiers(keys: &Keys) -> Held {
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

/// Whether `a` and `b` are the same press.
pub fn same(a: &Keys, b: &Keys) -> bool {
    pressed(&a.key, modifiers(a)) == pressed(&b.key, modifiers(b))
}

/// `key` held with `held` in one form: an upper-case letter is its letter
/// with ⇧, and a symbol a US layout types with ⇧ is its key with ⇧, as
/// Wren Runtime matches them. Two entries for one press have one form.
pub fn pressed(key: &str, held: Held) -> (String, Held) {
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

// F1 to F19, the function keys a Mac's keyboard has, written as a page's
// `KeyboardEvent.key` writes them, with no 0 before the number.
fn is_function_key(key: &str) -> bool {
    key.strip_prefix('F')
        .filter(|number| !number.starts_with('0'))
        .and_then(|number| number.parse::<u8>().ok())
        .is_some_and(|number| (1..=19).contains(&number))
}

// `key`'s character, if it is one, as a letter, a digit or a symbol is.
fn one_character(key: &str) -> Option<char> {
    let mut chars = key.chars();
    match (chars.next(), chars.next()) {
        (Some(only), None) => Some(only),
        _ => None,
    }
}

/// Whether Wren keeps `keys` for itself, so no command may take them:
/// Quit's ⌘Q, which Wren Runtime refuses to list; ⌘1 to ⌘9, the
/// favourites' (list.rs); and the keys of the system's own items in the
/// main menu (menus/main_menu.rs), which an entry for the same key would
/// take from them.
pub fn is_reserved(keys: &Keys) -> bool {
    reserved().any(|reserved| same(&reserved, keys))
}

fn reserved() -> impl Iterator<Item = Keys> {
    let system = [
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
    let favourites = DIGITS.map(|digit| Keys::new(digit).primary());
    system.into_iter().chain(favourites)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shifted_symbol_is_its_key_with_shift() {
        assert!(same(
            &Keys::new("+").primary(),
            &Keys::new("=").shift().primary()
        ));
        assert!(same(
            &Keys::new("T").primary(),
            &Keys::new("t").shift().primary()
        ));
        assert!(!same(&Keys::new("+").primary(), &Keys::new("=").primary()));
    }

    #[test]
    fn a_shortcut_needs_a_modifier_but_a_function_key() {
        assert!(is_shortcut(&Keys::new("k").primary()));
        assert!(is_shortcut(&Keys::new("ArrowUp").alt()));
        assert!(is_shortcut(&Keys::new("F5")));
        assert!(is_shortcut(&Keys::new("F19").shift()));
        assert!(!is_shortcut(&Keys::new("k")));
        assert!(!is_shortcut(&Keys::new("k").shift()));
        assert!(!is_shortcut(&Keys::new("F20")));
        assert!(!is_shortcut(&Keys::new("F05")));
        assert!(!is_shortcut(&Keys::new("Escape").primary()));
        assert!(!is_shortcut(&Keys::new("é").primary()));
    }

    #[test]
    fn the_systems_keys_are_reserved() {
        assert!(is_reserved(&Keys::new("q").primary()));
        assert!(is_reserved(&Keys::new("V").alt().primary()));
        assert!(is_reserved(&Keys::new("4").primary()));
        assert!(!is_reserved(&Keys::new("0").primary()));
    }
}
