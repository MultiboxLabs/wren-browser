// Windows' side of platform/shortcut.rs. None here yet: Windows registers
// no global shortcut until Plan 3 of WINDOWS_CHECKLIST.md gives it its own.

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
