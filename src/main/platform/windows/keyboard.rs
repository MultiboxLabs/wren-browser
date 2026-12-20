// Windows' side of platform/keyboard.rs. None here yet: Windows watches no
// keys for the tab switcher until Plan 3 of WINDOWS_CHECKLIST.md gives it
// its own.

use crate::platform::Key;

pub struct KeyWatch;

impl KeyWatch {
    pub fn new(_take: impl Fn(Key) -> bool + 'static) -> Option<KeyWatch> {
        None
    }
}
