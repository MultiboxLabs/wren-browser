// The hidden New Tab page every Browser of a browser window has. Chromium
// closes a Browser with its last tab, but a window keeps its Browser: with a
// tab of the app's own always there, no close or move of the others ends it.
//
// It is pinned, and first in Chromium's order. Chromium shows a neighbour of
// the active tab as that closes, the right one before the left, so it comes
// to the first tab only when no other is left. The window then shows the
// space empty. The user may be on it beside other tabs too, as Next Tab
// passes it, and nothing moves them off it.
//
// The page neither lists nor shows it (roles.rs), the session leaves it out,
// and it is unloaded while it is not the active tab (unload.rs). A Mini Wren
// has none, and closes with its tab.

use std::rc::Rc;
use std::time::Duration;

use wren::{Browser, BrowserTab, Change, ChangeKind, Error, MainThread};

use super::is_new_tab;
use super::roles::{self, Role};
use crate::app::State;

// How long a Browser that lost its placeholder waits for another. One that is
// closing loses its tabs one by one, and a tab added to it meanwhile may keep
// it open; Chromium waits half a second at most for their pages. It also
// keeps an extension that closes each new one from doing so without end.
const REPLACE_AFTER: Duration = Duration::from_secs(1);

/// Whether `tab` is its Browser's placeholder.
pub fn is_placeholder(state: &State, tab: BrowserTab) -> bool {
    roles::of(state, tab) == Role::Placeholder
}

/// Whether the Browser has a tab besides its placeholder.
pub fn has_tabs(state: &State, browser: &Browser) -> bool {
    super::all(browser)
        .into_iter()
        .any(|tab| !is_placeholder(state, tab))
}

/// Gives a Browser that a browser window has just taken its placeholder. If
/// its only tab is a New Tab page, as in one the app made, that is it.
/// Otherwise one is added, once Chromium is done opening the Browser.
pub fn start(state: &Rc<State>, mt: MainThread, browser: &Browser) {
    if let [tab] = super::all(browser)[..]
        && is_unused(tab)
    {
        if let Err(error) = roles::hold(state, tab) {
            eprintln!("Wren could not keep a placeholder: {error:?}");
        }
        return;
    }
    add_after(state, mt, browser, Duration::ZERO);
}

/// Keeps the placeholder as the Browser's tabs change: it goes back first if
/// it was moved. One that has left the New Tab page is a tab of the list from
/// then on, and another takes its place, as for one that closed.
pub fn settle(state: &Rc<State>, browser: &Browser, change: &Change) {
    let held = find(state, browser);
    // One tab's change comes often, and only the placeholder's own matters.
    if change.kind != ChangeKind::Tabs && (held.is_none() || change.tab != held) {
        return;
    }
    let hosted = state.windows.of(browser);
    if hosted.is_none_or(|window| window.is_mini_wren()) {
        return;
    }
    if let Some(tab) = held {
        if is_new_tab(&tab.url()) {
            if tab.index() != Some(0)
                && let Err(error) = tab.move_to(0)
            {
                eprintln!("Wren could not move a placeholder: {error:?}");
            }
            return;
        }
        roles::release(state, tab);
    }
    if let Some(mt) = MainThread::get() {
        add_after(state, mt, browser, REPLACE_AFTER);
    }
}

/// The Browser's placeholder, if it has one now.
fn find(state: &State, browser: &Browser) -> Option<BrowserTab> {
    // Where it is, unless something has just moved it.
    let first = browser.tab_at(0)?;
    if is_placeholder(state, first) {
        return Some(first);
    }
    super::all(browser)
        .into_iter()
        .find(|tab| is_placeholder(state, *tab))
}

// Whether `tab` is a New Tab page that no page opened, in no group or split.
fn is_unused(tab: BrowserTab) -> bool {
    is_new_tab(&tab.url())
        && tab.state().is_ok_and(|state| {
            state.opened_by.is_none() && state.group.is_none() && state.split.is_none()
        })
}

// Adds a placeholder to the Browser after `wait`, unless by then it has one,
// or it or its window is closing.
fn add_after(state: &Rc<State>, mt: MainThread, browser: &Browser, wait: Duration) {
    let state = Rc::downgrade(state);
    let browser = browser.clone();
    mt.after(wait, move |_| {
        let Some(state) = state.upgrade() else {
            return;
        };
        let window = state.windows.of(&browser);
        if window.is_none_or(|window| window.is_closing())
            || browser.tab_count() == 0
            || find(&state, &browser).is_some()
        {
            return;
        }
        if let Err(error) = add(&state, &browser) {
            eprintln!("Wren could not add a placeholder: {error:?}");
        }
    });
}

fn add(state: &State, browser: &Browser) -> Result<(), Error> {
    let tab = browser.add_tab("", Some(0), false)?;
    roles::hold(state, tab)?;
    // Chromium pins a tab after those already pinned.
    tab.move_to(0)
}
