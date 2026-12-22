// The keys beside a menu's items, as Windows writes them, such as "Ctrl+T".

use wren::{Shortcut, ShortcutAction, ShortcutModifiers};

/// The key the shortcut list gives `action`, if any, so a key the user
/// changed in Settings shows here too.
pub(super) fn label(keys: &[Shortcut], action: &ShortcutAction) -> Option<String> {
    let entry = keys.iter().find(|entry| &entry.action == action)?;
    Some(format(&entry.key, entry.modifiers))
}

/// `key`, named as `Shortcut::key` names one, held with `modifiers`.
pub(super) fn format(key: &str, modifiers: ShortcutModifiers) -> String {
    let mut parts = Vec::with_capacity(4);
    if modifiers.contains(ShortcutModifiers::PRIMARY)
        || modifiers.contains(ShortcutModifiers::CONTROL)
    {
        parts.push("Ctrl");
    }
    if modifiers.contains(ShortcutModifiers::ALT) {
        parts.push("Alt");
    }
    if modifiers.contains(ShortcutModifiers::SHIFT) {
        parts.push("Shift");
    }
    let key = match key {
        "ArrowUp" => "Up".into(),
        "ArrowDown" => "Down".into(),
        "ArrowLeft" => "Left".into(),
        "ArrowRight" => "Right".into(),
        "PageUp" => "Page Up".into(),
        "PageDown" => "Page Down".into(),
        "Escape" => "Esc".into(),
        other if other.len() == 1 => other.to_uppercase(),
        other => other.into(),
    };
    parts.push(&key);
    parts.join("+")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_keys_as_windows_does() {
        let primary_shift = ShortcutModifiers::PRIMARY | ShortcutModifiers::SHIFT;
        assert_eq!(format("t", ShortcutModifiers::PRIMARY), "Ctrl+T");
        assert_eq!(format("n", primary_shift), "Ctrl+Shift+N");
        assert_eq!(format("ArrowLeft", ShortcutModifiers::ALT), "Alt+Left");
        assert_eq!(
            format("PageDown", ShortcutModifiers::PRIMARY),
            "Ctrl+Page Down"
        );
        assert_eq!(format("Escape", ShortcutModifiers::empty()), "Esc");
    }
}
