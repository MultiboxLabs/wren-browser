// Keep Tab Warm: the favourites the user has each window keep open in the
// background, so their pages have loaded by the time they are wanted.
//
// A window has one tab for a favourite (open.rs), so a window is what is
// checked: whenever its tabs change, and as it gets or loses a Browser, each
// favourite kept warm that it shows but does not have open is opened, by the
// path a click takes. A check opens only what is missing, so one too many
// does no harm, and nothing needs to know why a tab went.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use wren::{Browser, MainThread};

use super::{Opens, open, profile_of};
use crate::app::State;
use crate::db::PinId;
use crate::features::tabs::REPLACE_AFTER;
use crate::features::windows::{BrowserWindow, WindowId};

/// The windows to be checked, each by the number of the check asked for last,
/// which is the one that runs.
#[derive(Default)]
pub(super) struct Checks {
    due: RefCell<HashMap<WindowId, u64>>,
    asked: Cell<u64>,
}

impl Checks {
    // Asks for a check of `window` in place of any it waits for, and answers
    // its number.
    fn ask(&self, window: WindowId) -> u64 {
        let number = self.asked.get() + 1;
        self.asked.set(number);
        self.due.borrow_mut().insert(window, number);
        number
    }

    // Whether check `number` of `window` is still the one to run, which it
    // then is no longer.
    fn take(&self, window: WindowId, number: u64) -> bool {
        let mut due = self.due.borrow_mut();
        let is_last = due.get(&window) == Some(&number);
        if is_last {
            due.remove(&window);
        }
        is_last
    }
}

/// Whether pin `id` is a favourite that is kept warm.
pub fn is_on(state: &State, id: PinId) -> bool {
    state.db.is_pin_kept_warm(id).unwrap_or_else(|error| {
        eprintln!("Wren could not tell whether a favourite is kept warm: {error}");
        false
    })
}

/// Keeps favourite `id` warm, opening it at once in each window that shows it,
/// or if it is kept warm, does so no longer, which leaves its tabs open.
pub fn toggle(state: &State, id: PinId) -> Result<(), String> {
    let on = !state.db.is_pin_kept_warm(id)?;
    state.db.set_pin_keep_warm(id, on)?;
    crate::ipc::broadcast_pins(state);
    if on {
        open_everywhere(state);
    }
    Ok(())
}

/// Checks the window of `browser` once its tabs have been still for
/// `REPLACE_AFTER`: each change to them starts the wait again, as the last may
/// be the first of a Browser that is closing. A Mini Wren has no favourites.
pub fn check_soon(state: &Rc<State>, browser: &Browser) {
    let window = state.windows.of(browser);
    let Some(window) = window.filter(|window| !window.is_mini_wren()) else {
        return;
    };
    let Some(mt) = MainThread::get() else {
        return;
    };
    let id = window.id;
    let number = state.pins.checks.ask(id);
    let state = Rc::downgrade(state);
    mt.after(REPLACE_AFTER, move |_| {
        if let Some(state) = state.upgrade()
            && state.pins.checks.take(id, number)
            && let Some(window) = state.windows.get(id)
        {
            open_missing(&state, &window);
        }
    });
}

/// Opens the favourites kept warm that any window shows and does not have
/// open, at once, for what the user has just done to one.
pub(super) fn open_everywhere(state: &State) {
    for window in state.windows.all() {
        open_missing(state, &window);
    }
}

// Opens the favourites kept warm that `window` shows and does not have open:
// in the Browser in front if that shows them, or else in another.
fn open_missing(state: &State, window: &BrowserWindow) {
    if window.is_mini_wren() || window.is_closing() {
        return;
    }
    let front = window.browser();
    let mut browsers = window.browsers();
    browsers.sort_by_key(|browser| front.as_ref() != Some(browser));
    for browser in browsers {
        if let Err(error) = open_missing_in(state, window, &browser) {
            eprintln!("Wren could not keep a favourite warm: {error}");
        }
    }
}

fn open_missing_in(state: &State, window: &BrowserWindow, browser: &Browser) -> Result<(), String> {
    // One with no tabs is closing.
    let Some(place) = window.place_of(browser).filter(|_| browser.tab_count() > 0) else {
        return Ok(());
    };
    let Some(profile) = profile_of(state, &place)? else {
        return Ok(());
    };
    let mut result = Ok(());
    for id in state.db.warm_favorites(&profile)? {
        // One that can't open doesn't keep the others from it.
        result = result.and(open(state, browser, &place, id, Opens::InBackground));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_check_a_window_asked_for_last_runs_and_once() {
        let checks = Checks::default();
        let (one, other) = (WindowId(1), WindowId(2));
        let first = checks.ask(one);
        let elsewhere = checks.ask(other);
        let last = checks.ask(one);
        assert!(!checks.take(one, first));
        assert!(checks.take(one, last));
        assert!(!checks.take(one, last));
        assert!(checks.take(other, elsewhere));
        // One asked for after the last ran is not taken for an earlier one.
        let next = checks.ask(one);
        assert!(!checks.take(one, first));
        assert!(checks.take(one, next));
    }
}
