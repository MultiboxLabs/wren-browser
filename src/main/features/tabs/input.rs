// Locks on tabs' input. Each tab has its own list of locks, and ignores
// input while any is on it. Each lock has an ID of its own (`InputLock`), so
// letting one go never lifts another held for another reason.
//
// A tab holds some locks of its own, as one behind a peek does (peeks/), and
// they stay with it wherever it goes.
//
// A window holds some locks on all its tabs at once, as a dialog does with
// its scrim over the window. Its tabs have the lock while it holds it,
// those that come to the window too, and a tab that moves to another
// window takes that window's instead. Every lock a window holds is its
// page's, so they all go with the page, should it crash or load again
// under a dialog (`page_gone`).
//
// Wren Runtime refuses the keyboard to a tab that ignores input, so a tab
// given it then (`give_keyboard`) waits, and has it as the window lets go of
// its last lock, if it is still the active tab in front. A dialog's answer
// that makes a tab active, such as a move to another space, so leaves the
// keyboard on that tab and not on the page.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use serde::Deserialize;
use ts_rs::TS;
use wren::{Browser, BrowserTab, MainThread};

use crate::app::State;
use crate::features::commands;
use crate::features::windows::BrowserWindow;

/// Why a tab ignores input. Each is held and let go on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "TabInputLock")]
pub enum InputLock {
    /// One of Wren's dialogs is up, its scrim over the window
    /// (components/ui/dialog/dialog.tsx).
    Dialog,
    /// A peek is open in front of the tab, its overlay over it (peeks/).
    /// The app holds it, and a page can't name it, as the locks a page
    /// names are its window's.
    #[serde(skip_deserializing)]
    #[ts(skip)]
    Peek,
}

impl InputLock {
    // Whether a window holds it on all its tabs, so a tab has it only while
    // in that window.
    fn is_window_wide(self) -> bool {
        match self {
            InputLock::Dialog => true,
            InputLock::Peek => false,
        }
    }
}

/// The locks a window holds on all its tabs.
#[derive(Default)]
pub struct WindowInputLocks(RefCell<HashSet<InputLock>>);

impl WindowInputLocks {
    /// Whether the window holds `lock` on its tabs.
    pub fn holds(&self, lock: InputLock) -> bool {
        self.0.borrow().contains(&lock)
    }
}

/// Per-tab input locks and tabs waiting for keyboard focus once unlocked.
#[derive(Default)]
pub(crate) struct Input {
    // By tab, whose ID is the app's own whichever Browser it is in. A tab
    // with no lock on it has no entry.
    locks: RefCell<HashMap<BrowserTab, HashSet<InputLock>>>,
    // Tabs given the keyboard while they ignored input.
    waiting: RefCell<HashSet<BrowserTab>>,
}

/// Gives `tab`'s page the keyboard, or, while it ignores input, once its
/// window lets go of its last lock.
pub fn give_keyboard(state: &State, tab: BrowserTab) {
    if is_locked(state, tab) {
        state.tabs.input.waiting.borrow_mut().insert(tab);
    } else {
        let _ = tab.focus();
    }
}

/// Gives `tab`, the active one of a Browser in front, the keyboard if its page
/// has come into the window's page, which asks for it only once it is active.
pub fn active_page_moved(state: &State, tab: BrowserTab) {
    if tab.state().is_ok_and(|state| state.in_element) {
        give_keyboard(state, tab);
    }
}

/// Gives the page of `browser`'s active tab the keyboard back, as something of
/// the window's that had it closes, such as the omnibox or the find bar. Not a
/// New Tab page: Chromium would ask for the address field for it, and the
/// omnibox that closed would open again.
pub fn give_back_keyboard(state: &State, browser: &Browser) {
    if let Some(tab) = browser.active_tab()
        && !super::is_new_tab(&tab.url())
    {
        give_keyboard(state, tab);
    }
}

/// Holds `lock` on `window`'s tabs, or lets it go.
pub fn set_on_window(
    state: &State,
    mt: MainThread,
    window: &BrowserWindow,
    lock: InputLock,
    held: bool,
) {
    let was_locked = !window.input_locks.0.borrow().is_empty();
    let changed = toggle(&mut window.input_locks.0.borrow_mut(), lock, held);
    // Its active tab in front, if it waits for the keyboard.
    let waiting = window
        .browser()
        .and_then(|browser| browser.active_tab())
        .filter(|tab| state.tabs.input.waiting.borrow().contains(tab));
    for browser in window.browsers() {
        for tab in super::all(&browser) {
            change(state, tab, |on_tab| {
                toggle(on_tab, lock, held);
            });
        }
    }
    // A tab that ignores input can still take keys from an input method and
    // the Tab key, so the page takes the keyboard from it.
    if held && !was_locked {
        let _ = window.page.web_view.focus();
    }
    if let Some(tab) = waiting.filter(|tab| !is_locked(state, *tab)) {
        let _ = tab.focus();
    }
    if lock == InputLock::Dialog && changed {
        commands::update_front_menu(state, mt);
    }
}

/// Holds `lock`, one of a tab's own, on `tab`, or lets it go.
pub fn set_on_tab(state: &State, tab: BrowserTab, lock: InputLock, held: bool) {
    debug_assert!(!lock.is_window_wide(), "a window holds {lock:?}");
    change(state, tab, |on_tab| {
        toggle(on_tab, lock, held);
    });
}

/// Lets go every lock `window`'s page held, as the page has gone.
pub fn page_gone(state: &State, mt: MainThread, window: &BrowserWindow) {
    let held: Vec<InputLock> = window.input_locks.0.borrow().iter().copied().collect();
    for lock in held {
        set_on_window(state, mt, window, lock, false);
    }
}

/// Gives `browser`'s tabs the locks `window` holds on all its tabs in place
/// of any window's before, as it comes to the window and as tabs come to
/// it. A tab's own locks stay.
pub fn follow(state: &State, window: &BrowserWindow, browser: &Browser) {
    let of_window: Vec<InputLock> = window.input_locks.0.borrow().iter().copied().collect();
    for tab in super::all(browser) {
        change(state, tab, |on_tab| {
            on_tab.retain(|lock| !lock.is_window_wide());
            on_tab.extend(of_window.iter().copied());
        });
    }
}

/// Forgets the locks of tabs that have closed.
pub fn forget_closed(state: &State) {
    let locked: Vec<BrowserTab> = state.tabs.input.locks.borrow().keys().copied().collect();
    let closed_locked: Vec<BrowserTab> = locked
        .into_iter()
        .filter(|tab| tab.browser().is_none())
        .collect();
    if !closed_locked.is_empty() {
        let mut locks = state.tabs.input.locks.borrow_mut();
        for tab in closed_locked {
            locks.remove(&tab);
        }
    }
    let waiting: Vec<BrowserTab> = state.tabs.input.waiting.borrow().iter().copied().collect();
    let closed_waiting: Vec<BrowserTab> = waiting
        .into_iter()
        .filter(|tab| tab.browser().is_none())
        .collect();
    if !closed_waiting.is_empty() {
        let mut map = state.tabs.input.waiting.borrow_mut();
        for tab in closed_waiting {
            map.remove(&tab);
        }
    }
}

fn is_locked(state: &State, tab: BrowserTab) -> bool {
    state.tabs.input.locks.borrow().contains_key(&tab)
}

fn toggle(locks: &mut HashSet<InputLock>, lock: InputLock, held: bool) -> bool {
    if held {
        locks.insert(lock)
    } else {
        locks.remove(&lock)
    }
}

// Changes `tab`'s locks. The tab ignores input while it has any, and waits
// for the keyboard no longer once it has none.
fn change(state: &State, tab: BrowserTab, change: impl FnOnce(&mut HashSet<InputLock>)) {
    let (was_locked, locked) = {
        let mut locks = state.tabs.input.locks.borrow_mut();
        let mut on_tab = locks.remove(&tab).unwrap_or_default();
        let was_locked = !on_tab.is_empty();
        change(&mut on_tab);
        let locked = !on_tab.is_empty();
        if locked {
            locks.insert(tab, on_tab);
        }
        (was_locked, locked)
    };
    if !locked {
        state.tabs.input.waiting.borrow_mut().remove(&tab);
    }
    if locked != was_locked {
        // It fails only for a tab that has closed.
        let _ = tab.set_ignores_input(locked);
    }
}
