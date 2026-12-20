// The labels Windows' menus show for keys, such as "Ctrl+T", as Windows
// writes them. macOS menus draw their own.

use wren::{ShortcutAction, ShortcutModifiers};

use crate::app::State;

/// Human-readable shortcut label for `action` on Windows (e.g. `"Ctrl+T"`),
/// reading from the active shortcut list so user customisations stay in sync.
pub fn label_for(state: &State, action: &ShortcutAction) -> Option<String> {
    let entries = state.shortcuts.active.borrow();
    let entry = entries.iter().find(|entry| &entry.action == action)?;
    Some(format_windows_shortcut(&entry.key, entry.modifiers))
}

pub fn format_windows_shortcut(key: &str, modifiers: ShortcutModifiers) -> String {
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
    let key_label: String = match key {
        "ArrowUp" => "Up".into(),
        "ArrowDown" => "Down".into(),
        "ArrowLeft" => "Left".into(),
        "ArrowRight" => "Right".into(),
        "Tab" => "Tab".into(),
        "Enter" => "Enter".into(),
        "Escape" => "Esc".into(),
        other if other.len() == 1 => other.to_uppercase(),
        other => other.into(),
    };
    parts.push(&key_label);
    parts.join("+")
}
