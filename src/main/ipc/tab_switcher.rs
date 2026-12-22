// The tab switcher: the key of Tab Switcher (Forward), ⌃Tab unless the user
// changed it, shows the five tabs used last, the last used first, with the
// one before the active tab selected; each press more selects the next, and
// Tab Switcher (Back)'s the one before. Letting go of the key's modifier
// goes to the tab selected, and Escape leaves it. The app hears the keys
// (shortcuts/) and the release (platform/keyboard.rs), and tells the page;
// the page keeps the order the tabs were used in, and draws the switcher
// (components/tab-switcher/), each card with its tab's picture
// (`tabs.preview`).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use serde::Serialize;
use wren::{ShortcutModifiers, WebView};

use super::WindowRef;
use crate::analytics::Event;
use crate::app::State;
use crate::platform::{Key, KeyWatch};
use crate::shortcuts::SwitcherStep;
use crate::windows::{BrowserWindow, Kind, WindowId};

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

pub fn handle(web_view: &WebView, window: &WindowRef) {
    let weak = window.clone();
    let _ = web_view.handle("tabSwitcher.closed", move |()| -> Result<(), &str> {
        let state = weak.state()?;
        if state
            .tab_switcher
            .open
            .get()
            .is_some_and(|open| open.window == weak.id)
        {
            state.tab_switcher.open.set(None);
        }
        Ok(())
    });
}

/// Starts hearing the keys that end the switcher, for as long as the app runs.
pub fn watch_tab_switcher_keys(state: &Rc<State>) {
    let weak = Rc::downgrade(state);
    let keys = KeyWatch::new(move |key| weak.upgrade().is_some_and(|state| take_key(&state, key)));
    *state.tab_switcher.keys.borrow_mut() = keys;
}

/// Moves the tab switcher by `step`, opening it if it is closed, for a key
/// that holds `held`. Whether it could: only a browser window with tabs has
/// one, so elsewhere, as in DevTools' window, the key goes on. A window
/// under a dialog, Chromium's or Wren's, switches no tabs.
pub fn step_tab_switcher(state: &State, step: SwitcherStep, held: ShortcutModifiers) -> bool {
    let switcher = &state.tab_switcher;
    let open = switcher.open.get();
    let window = open
        .and_then(|open| state.windows.get(open.window))
        .or_else(|| state.windows.active(Kind::Tabbed))
        .filter(|window| window.browser_with_tabs(state).is_some() && !window.has_dialog());
    let Some(window) = window else {
        return false;
    };
    // Counted as it opens, however it closes, and not for each step.
    if open.is_none_or(|open| open.window != window.id) {
        state.analytics.record(Event::TabSwitcherUsed);
    }
    let by = match step {
        SwitcherStep::Forward => 1,
        SwitcherStep::Back => -1,
    };
    send(&window, "tabSwitcher.step", &by);
    let held = holding(open, window.id, held);
    if held.is_empty() {
        // Nothing will be let go of, so the tab is chosen at once.
        switcher.open.set(None);
        send(&window, "tabSwitcher.release", &());
    } else {
        switcher.open.set(Some(Open {
            window: window.id,
            held,
        }));
    }
    true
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
    let name = match key {
        Key::NotHeld(modifiers) if !modifiers.intersects(open.held) => return false,
        Key::NotHeld(_) => "tabSwitcher.release",
        Key::Escape => "tabSwitcher.cancel",
    };
    switcher.open.set(None);
    let Some(window) = state.windows.get(open.window) else {
        return false;
    };
    send(&window, name, &());
    true
}

fn send(window: &BrowserWindow, name: &str, value: &impl Serialize) {
    let _ = window.page.web_view.send(name, value);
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
