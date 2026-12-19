// Windows' side of platform/keyboard.rs (stubbed until Plan 3).

use crate::platform::Key;

pub struct KeyWatch;

impl KeyWatch {
    pub fn new(_take: impl Fn(Key) -> bool + 'static) -> Option<KeyWatch> {
        None
    }
}
