// The keys that end the tab switcher (ipc/tab_switcher.rs), read from the
// app's keyboard events before a page, Chromium or the menu sees them, as a
// page that has the keyboard hears a modifier let go where the app would
// not. The keys that open it are in Wren Runtime's list (shortcuts/). Each
// platform gives the same `Key`s from its own events.

use wren::ShortcutModifiers;

use super::current;

/// A key the tab switcher may take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// A modifier changed, and these are not held, the one just let go of
    /// among them. On Windows Control is PRIMARY alone, as in Wren
    /// Runtime's list.
    NotHeld(ShortcutModifiers),
    Escape,
}

/// Watches the app's keyboard events for as long as it is kept.
pub struct KeyWatch {
    // Kept for its drop, which stops the watch.
    _native: current::keyboard::KeyWatch,
}

impl KeyWatch {
    /// `take` hears each `Key`, and answers whether it took it: a key it
    /// takes goes no further. A modifier let go always goes on, as it
    /// would have.
    pub fn new(take: impl Fn(Key) -> bool + 'static) -> Option<KeyWatch> {
        current::keyboard::KeyWatch::new(take).map(|native| KeyWatch { _native: native })
    }
}
