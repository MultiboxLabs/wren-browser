// Closing: a window's close button, ⌘W, and what a window does as one of
// its Browsers closes. Chromium closes a Browser whose last tab closes, and
// a window goes only once its Browsers have (`browser_closed`).

use std::rc::Rc;

use wren::{Browser, MainThread};

use crate::app::State;
use crate::features::analytics::TabFrom;
use crate::features::commands;
use crate::features::downloads;
use crate::features::quit_warning;
use crate::features::sidebar::items;
use crate::features::tab_switcher;
use crate::features::tabs;
use crate::features::windows::{self, BrowserWindow, Place, WindowId};
use crate::ipc;
use crate::platform::QUITS_WITH_LAST_WINDOW;

/// The close button of window `id`. Where the last window quits the app
/// (not on a Mac), a sole open window that is not a Mini Wren is kept with
/// its session for the next run. A Mini Wren stays open if a tabbed window
/// closes while it is still in use, and closes cleanly first (returning
/// focus to its previous app) before quitting if it was the last window.
/// Any other window is forgotten, and leaves by closing its Browsers, as
/// Chrome's does, and goes once they have. A page's "Leave site?" may keep
/// them all open, and the window with them, still kept.
pub fn close(state: &Rc<State>, mt: MainThread, id: WindowId) {
    let Some(window) = state.windows.get(id) else {
        return;
    };
    if window.is_closing() {
        return;
    }
    if should_quit_on_close(
        QUITS_WITH_LAST_WINDOW,
        state.windows.len(),
        window.is_mini_wren(),
    ) {
        return mt.quit();
    }
    close_and_forget(state, mt, window);
}

/// Closes and forgets a window whose profile was deleted, without ever
/// triggering `should_quit_on_close` or quitting the app when removed
/// (deleting a profile from Settings or cleaning up a stale startup row must
/// not quit the app).
pub(super) fn close_gone_profile(state: &Rc<State>, mt: MainThread, id: WindowId) {
    let Some(window) = state.windows.get(id) else {
        return;
    };
    window.mark_gone_profile();
    if window.is_closing() {
        return;
    }
    close_and_forget(state, mt, window);
}

fn close_and_forget(state: &Rc<State>, mt: MainThread, window: Rc<BrowserWindow>) {
    let id = window.id;
    if window.has_browsers() {
        let state = Rc::downgrade(state);
        let closed = window.clone();
        return window.close_browsers(move || {
            if let Some(state) = state.upgrade()
                && closed.is_kept()
            {
                windows::forget(&state, &closed);
            }
        });
    }
    if !window.mark_closing() {
        return;
    }
    if window.is_kept() {
        windows::forget(state, &window);
    }
    // It has no Browser to close, and is not dropped inside its own
    // delegate's call.
    let state = Rc::downgrade(state);
    mt.later(move |mt| {
        if let Some(state) = state.upgrade() {
            remove(&state, mt, id);
        }
    });
}

/// ⌘W: the omnibox for a new tab, as if it were that tab; else the space
/// the user makes, which the window comes back from; else the active tab;
/// or, with none of its own, the window, as Chrome's goes with its last
/// tab.
pub fn close_tab(state: &Rc<State>, mt: MainThread, window: &BrowserWindow) {
    if window.omnibox.is_new_tab() {
        return ipc::send_close_omnibox(window);
    }
    if window.left_space().is_some() {
        if let Err(error) = windows::cancel_new_space(state, window.id) {
            eprintln!("Wren could not leave the new space: {error}");
        }
        return;
    }
    let active = window
        .browser_with_tabs(state)
        .and_then(|browser| Some((browser.active_tab()?, browser)));
    match active {
        Some((tab, browser)) => {
            let closed = tabs::closes::close_active(state, &browser, tab, TabFrom::Command);
            if let Err(error) = closed {
                eprintln!("Wren could not close the tab: {error}");
            }
        }
        None => close(state, mt, window.id),
    }
}

/// `browser` closed, which a window showed: Chromium closes a Browser whose
/// last tab closes. Its window stays, with the space empty, unless the user
/// is closing the window: that goes with its last Browser, and the app with
/// the last window where it quits so. A window on a profile stays too: at
/// quit, each Browser closes before the app hears of the quit, and the
/// window must be kept. One whose profile was deleted goes with it
/// (`leave_gone_profiles`). A Mini Wren goes with its Browser,
/// always.
pub fn browser_closed(state: &Rc<State>, mt: MainThread, browser: &Browser) {
    let Some(window) = state.windows.of(browser) else {
        return;
    };
    let place = window.remove(browser);
    if window.is_mini_wren() {
        remove(state, mt, window.id);
        return;
    }
    if window.is_closing() {
        if !window.has_browsers() {
            remove(state, mt, window.id);
        }
        return;
    }
    if place.is_some() && place == window.place() {
        ipc::send_no_browser(&window);
        windows::update_title(state, &window);
    } else if let Some(place) = place {
        ipc::send_no_tabs_for(&window, &place);
    }
}

/// Closes every Browser showing `place` across all open windows, all or none,
/// calling `done` once Chromium confirms (or cancels via `beforeunload`).
pub fn close_place(
    state: &State,
    place: &Place,
    done: impl FnOnce(Result<(), wren::Error>) + 'static,
) {
    let browsers: Vec<Browser> = state
        .windows
        .all()
        .iter()
        .filter_map(|window| window.browser_of(place))
        .collect();
    if browsers.is_empty() {
        return done(Ok(()));
    }
    Browser::close_all(&browsers, done);
}

// Removes window `id` through the single cleanup path once its Browsers have
// closed (or it had none). `windows::forget` stays outside this helper so a
// sole window on Windows is still kept across quit.
fn remove(state: &Rc<State>, mt: MainThread, id: WindowId) {
    let Some(window) = state.windows.get(id) else {
        return;
    };
    let gone_profile = window.is_gone_profile();
    window.fail_all_opening("The window is closing.");
    if window.is_mini_wren() {
        windows::mini_wren::closed(state, &window);
    }
    downloads::shelf::done(state, id);
    tab_switcher::closed(state, id);
    quit_warning::window_closing(state, id);
    items::forget_crossing(state, id);
    state.windows.remove(id);
    commands::update_front_menu(state, mt);
    let remaining = state.windows.len();
    if should_quit_after_remove(QUITS_WITH_LAST_WINDOW, remaining, gone_profile) {
        mt.quit();
    } else if gone_profile && QUITS_WITH_LAST_WINDOW && remaining == 0 {
        windows::open_recent(state, mt);
    }
}

/// Whether closing a window should quit the app immediately, before forgetting
/// the window, so Chromium preserves its session for next launch. Only fires
/// for the sole open window (not a Mini Wren, which closes cleanly first).
fn should_quit_on_close(
    quits_with_last_window: bool,
    window_count: usize,
    is_mini_wren: bool,
) -> bool {
    quits_with_last_window && !is_mini_wren && window_count <= 1
}

/// Whether removing a closed window should quit the app because none remain.
/// Windows closed because their profile was deleted never quit the app.
fn should_quit_after_remove(
    quits_with_last_window: bool,
    remaining_windows: usize,
    gone_profile: bool,
) -> bool {
    quits_with_last_window && remaining_windows == 0 && !gone_profile
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macos_never_quits_when_last_window_closes() {
        for count in [0, 1, 2] {
            assert!(!should_quit_on_close(false, count, false));
            assert!(!should_quit_on_close(false, count, true));
            assert!(!should_quit_after_remove(false, count, false));
            assert!(!should_quit_after_remove(false, count, true));
        }
    }

    #[test]
    fn windows_quits_immediately_only_for_sole_tabbed_window() {
        assert!(should_quit_on_close(true, 1, false));
        assert!(should_quit_on_close(true, 0, false));
        assert!(!should_quit_on_close(true, 2, false));
        // A sole Mini Wren closes cleanly first instead of short-circuiting.
        assert!(!should_quit_on_close(true, 1, true));
        assert!(!should_quit_on_close(true, 2, true));
    }

    #[test]
    fn windows_quits_after_removing_last_window_unless_profile_was_deleted() {
        assert!(should_quit_after_remove(true, 0, false));
        assert!(!should_quit_after_remove(true, 0, true));
        assert!(!should_quit_after_remove(true, 1, false));
        assert!(!should_quit_after_remove(true, 2, false));
    }
}
