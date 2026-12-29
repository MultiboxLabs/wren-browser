// The tab switcher: the key of Tab Switcher (Forward), ⌃Tab unless the user
// changed it, shows the five tabs used last, the last used first, with the
// one before the active tab selected; each press more selects the next, and
// Tab Switcher (Back)'s the one before. Letting go of the key's modifier
// goes to the tab selected, and Escape leaves it. The app hears the keys
// (shortcuts/) and the release (platform/keyboard.rs), and tells the page
// (ipc/tab_switcher.rs); the page keeps the order the tabs were used in, and
// draws the switcher (features/tab-switcher/), each card with its tab's
// picture (`tabs.preview`). That is Settings' Visual; with Classic, the keys
// run Select Next Tab and Select Previous Tab, and no switcher shows.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wren::ShortcutModifiers;

use crate::app::State;
use crate::db::TabSwitcherMode;
use crate::features::analytics::{self, Event};
use crate::features::commands::FixedCommand;
use crate::features::shortcuts::SwitcherStep;
use crate::features::windows::{Kind, WindowId};
use crate::ipc;
use crate::platform::{Key, KeyWatch};

// The tab switcher while it is open.
#[derive(Clone, Copy)]
struct Open {
    window: WindowId,
    // The modifiers of the key that opened it. Letting go of any of them
    // chooses the tab.
    held: ShortcutModifiers,
}

/// What the tab switcher keeps between calls.
#[derive(Default)]
pub struct TabSwitcher {
    open: Cell<Option<Open>>,
    // Hears the keys that end it while it is kept.
    keys: RefCell<Option<KeyWatch>>,
}

/// Window `id`'s page closed its switcher.
pub fn closed(state: &State, id: WindowId) {
    let open = &state.tab_switcher.open;
    if open.get().is_some_and(|open| open.window == id) {
        open.set(None);
    }
}

/// Starts hearing the keys that end the switcher, for as long as the app runs.
pub fn watch_keys(state: &Rc<State>) {
    let weak = Rc::downgrade(state);
    let keys = KeyWatch::new(move |key| weak.upgrade().is_some_and(|state| take_key(&state, key)));
    *state.tab_switcher.keys.borrow_mut() = keys;
}

/// What becomes of a key of the tab switcher's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stepped {
    /// The switcher took it.
    Switcher,
    /// It runs this command instead, which is the caller's to run.
    Command(FixedCommand),
    /// It goes on, as there are no tabs to switch.
    Nothing,
}

/// Takes a key of the tab switcher's that holds `held`: moves the switcher by
/// `step`, opening it if it is closed, or names the command to run where
/// Settings has no switcher show. Only a browser window with tabs switches
/// them, so elsewhere, as in DevTools' window, the key goes on. A window under
/// a dialog, Chromium's or Wren's, switches no tabs.
pub fn step(state: &State, step: SwitcherStep, held: ShortcutModifiers) -> Stepped {
    let switcher = &state.tab_switcher;
    let open = switcher.open.get();
    let window = open
        .and_then(|open| state.windows.get(open.window))
        .or_else(|| state.windows.active(Kind::Tabbed))
        .filter(|window| window.browser_with_tabs(state).is_some() && !window.has_dialog());
    let Some(window) = window else {
        return Stepped::Nothing;
    };
    if mode(state) == TabSwitcherMode::Classic {
        return Stepped::Command(match step {
            SwitcherStep::Forward => FixedCommand::SelectNextTab,
            SwitcherStep::Back => FixedCommand::SelectPreviousTab,
        });
    }
    // Counted as it opens, however it closes, and not for each step.
    if open.is_none_or(|open| open.window != window.id) {
        analytics::record(state, Event::TabSwitcherUsed);
    }
    let by = match step {
        SwitcherStep::Forward => 1,
        SwitcherStep::Back => -1,
    };
    ipc::send_tab_switcher_step(&window, by);
    let held = holding(open, window.id, held);
    if held.is_empty() {
        // Nothing will be let go of, so the tab is chosen at once.
        switcher.open.set(None);
        ipc::send_tab_switcher_release(&window);
    } else {
        switcher.open.set(Some(Open {
            window: window.id,
            held,
        }));
    }
    Stepped::Switcher
}

// What the keys do. Settings that can't be read show the switcher, as they do
// by default.
fn mode(state: &State) -> TabSwitcherMode {
    state
        .db
        .settings()
        .map(|settings| settings.tab_switcher)
        .unwrap_or_default()
}

// The modifiers that hold the switcher open in `window` after a key that
// holds `held`, as `open` was before it. The key that opened it says, so
// with ⌥Q and ⌥⌘Q, letting go of ⌘ to turn forward again chooses nothing
// while ⌥ is held. Never Shift, which is let go of to turn too.
fn holding(open: Option<Open>, window: WindowId, held: ShortcutModifiers) -> ShortcutModifiers {
    match open {
        Some(open) if open.window == window => open.held,
        _ => ShortcutModifiers::from_bits_retain(held.bits() & !ShortcutModifiers::SHIFT.bits()),
    }
}

// Whether the switcher takes `key`: the release of a modifier that holds it
// open, and Escape, while it is open.
fn take_key(state: &State, key: Key) -> bool {
    let switcher = &state.tab_switcher;
    let Some(open) = switcher.open.get() else {
        return false;
    };
    let chooses = match key {
        Key::NotHeld(modifiers) if !modifiers.intersects(open.held) => return false,
        Key::NotHeld(_) => true,
        Key::Escape => false,
    };
    switcher.open.set(None);
    let Some(window) = state.windows.get(open.window) else {
        return false;
    };
    if chooses {
        ipc::send_tab_switcher_release(&window);
    } else {
        ipc::send_tab_switcher_cancel(&window);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::ShortcutModifiers as Held;
    use super::*;

    const WINDOW: WindowId = WindowId(1);

    #[test]
    fn any_modifier_but_shift_holds_it_open() {
        let opened_by = |held| holding(None, WINDOW, held);
        assert_eq!(opened_by(Held::CONTROL | Held::SHIFT), Held::CONTROL);
        assert_eq!(opened_by(Held::ALT), Held::ALT);
        assert_eq!(
            opened_by(Held::ALT | Held::PRIMARY),
            Held::ALT | Held::PRIMARY
        );
        // F9, alone or with Shift.
        assert!(opened_by(Held::empty()).is_empty());
        assert!(opened_by(Held::SHIFT).is_empty());
    }

    #[test]
    fn the_key_that_opened_it_says_what_holds_it_open() {
        let open = Some(Open {
            window: WINDOW,
            held: Held::ALT,
        });
        let both = Held::ALT | Held::PRIMARY;
        assert_eq!(holding(open, WINDOW, both), Held::ALT);
        // One left open in a window that has gone says nothing of another's.
        assert_eq!(holding(open, WindowId(2), both), both);
    }
}
