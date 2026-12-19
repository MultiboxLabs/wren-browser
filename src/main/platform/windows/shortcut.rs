// Windows' side of platform/shortcut.rs (stubbed until Plan 3).

use wren::ShortcutModifiers;

pub struct GlobalShortcut;

impl GlobalShortcut {
    pub fn new(
        _key: &str,
        _modifiers: ShortcutModifiers,
        _on_press: impl Fn() + 'static,
    ) -> Option<GlobalShortcut> {
        None
    }
}
