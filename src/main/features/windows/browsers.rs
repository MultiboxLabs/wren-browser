// Where each Browser goes, and getting it there: one the app makes for a
// window's place, and one Chromium opens, which goes back where it was if
// it was restored, or else gets a window of its own (open.rs).

use std::rc::Rc;

use wren::{Browser, MainThread, Profile, ProfileKind};

use crate::app::State;
use crate::db::SpaceId;
use crate::features::commands;
use crate::features::pins::keep_warm;
use crate::features::spaces;
use crate::features::tabs::placeholder;
use crate::features::windows::{self, BrowserWindow, Kind, OpenStart, Place, WindowId};
use crate::ipc;

/// Calls `then` with window `id`'s Browser for `place`, making one first
/// if it has none, queueing behind one already on the way, or answering
/// `Err` if the window is closing, the space is gone, or opening fails.
pub fn with_browser_of(
    state: &Rc<State>,
    mt: MainThread,
    id: WindowId,
    place: Place,
    then: impl FnOnce(Result<Browser, String>) + 'static,
) {
    let Some(window) = state.windows.get(id).filter(|w| !w.is_closing()) else {
        return then(Err("The window is closing.".into()));
    };
    match window.begin_opening(&place, Box::new(then)) {
        OpenStart::Open(browser, waiter) => waiter(Ok(browser)),
        OpenStart::Queued => {}
        OpenStart::Started => start_opening(state, mt, id, place),
    }
}

/// Ensures window `id` has a Browser for `place`, making one with its
/// placeholder if none exists yet (fire-and-forget wrapper over
/// `with_browser_of`).
pub fn open_browser(state: &Rc<State>, mt: MainThread, id: WindowId, place: Place) {
    with_browser_of(state, mt, id, place, |_| {});
}

fn start_opening(state: &Rc<State>, mt: MainThread, id: WindowId, place: Place) {
    open_profile_of(state, mt, place.clone(), {
        let state = state.clone();
        move |result| {
            let profile = match result {
                Ok(profile) => profile,
                Err(error) => return failed_browser(&state, id, &place, &error),
            };
            let created = state.clone();
            profile.create_browser("", move |result| {
                let state = created;
                let browser = match result {
                    Ok(browser) => browser,
                    Err(error) => return failed_browser(&state, id, &place, &error.to_string()),
                };
                // A window closed in the meantime takes no Browser, nor a
                // space's that was deleted. Clear the slot so a cancelled
                // beforeunload close never leaves the space wedged in Opening.
                let window = state.windows.get(id);
                let Some(window) = window.filter(|w| !w.is_closing() && w.is_opening(&place))
                else {
                    browser.close(|_| {});
                    if let Some(window) = state.windows.get(id) {
                        window.fail_opening(&place, "The window is closing.");
                    }
                    return;
                };
                let waiters = window.take_waiters(&place);
                host(&state, mt, &window, place, &browser);
                for waiter in waiters {
                    waiter(Ok(browser.clone()));
                }
                // Tabs held for want of a Browser open now (held_tabs.rs).
                windows::open_held(&state, mt);
            });
        }
    });
}

/// Calls `then` with the profile `place` is on, opened: a space's, by
/// its row, or the profile's own, or its off-the-record side; or with
/// why there is none.
pub(super) fn open_profile_of(
    state: &State,
    mt: MainThread,
    place: Place,
    then: impl FnOnce(Result<Profile, String>) + 'static,
) {
    let (profile, off_the_record) = match place {
        Place::Space(space) => match state.db.space(space) {
            Ok(Some(row)) => (row.profile, false),
            Ok(None) => return then(Err("The space is gone.".into())),
            Err(error) => return then(Err(error)),
        },
        Place::Profile { id, off_the_record } => (id, off_the_record),
    };
    mt.open_profile(Some(&profile), move |result| {
        let result = match off_the_record {
            true => result.and_then(|profile| profile.off_the_record()),
            false => result,
        };
        then(result.map_err(|error| format!("{error:?}")));
    });
}

fn failed_browser(state: &State, id: WindowId, place: &Place, error: &str) {
    eprintln!("Wren opened no Browser: {error}");
    if let Some(window) = state.windows.get(id) {
        window.fail_opening(place, error);
    }
}

/// The default place for `profile`: `preferred` space if it belongs to
/// `profile`, else the last-used tabbed window's space of `profile`, else
/// `profile`'s most recently used space, or `Place::of_profile(profile)` for
/// off-the-record profiles and profiles without spaces.
pub(super) fn default_place_for(
    state: &State,
    mt: MainThread,
    profile: &Profile,
    preferred: Option<SpaceId>,
) -> Place {
    let own = Place::of_profile(profile);
    if own.is_off_the_record() {
        return own;
    }
    let of_profile = |space: &SpaceId| spaces::is_of(state, *space, profile);
    preferred
        .filter(of_profile)
        .or_else(|| {
            state
                .windows
                .last_used(Kind::Tabbed)?
                .space()
                .filter(of_profile)
        })
        .or_else(|| spaces::recent(state, mt, profile))
        .map_or(own, Place::Space)
}

/// Shows a Browser Chromium opened: a restored one back where it was
/// (`place_tagged`), and any other (a link opened in a new window) in a
/// window of its own, on the space it came from: its opener's, or else
/// that of the tabbed window used last, as New Window's, if either is of
/// its profile; otherwise its profile's most recently used space. A profile
/// with no space gets a window on the profile. At startup, it goes in
/// the window that waits for its first. Chromium names the opener of a
/// link opened in a new window, noopener or not. An off-the-record one
/// gets an
/// off-the-record window of its own.
pub fn place_opened(state: &Rc<State>, mt: MainThread, browser: Browser, opener: Option<Browser>) {
    let Some(profile) = browser.profile() else {
        browser.close(|_| {});
        return;
    };
    if profile.kind() == ProfileKind::OffTheRecord {
        host_opened(state, mt, &browser, Place::of_profile(&profile), None);
        return;
    }
    if windows::place_tagged(state, mt, &browser, &profile) {
        return;
    }
    if windows::is_left_by_closed_window(state, &browser) {
        browser.close(|_| {});
        return;
    }
    let preferred = opener.and_then(|opener| state.windows.of(&opener)?.space_opened_from(&opener));
    let place = default_place_for(state, mt, &profile, preferred);
    let space = place.space();
    if host_opened(state, mt, &browser, place, state.windows.waiting())
        && let Some(space) = space
    {
        spaces::touch(state, space);
    }
}

// Shows a Browser Chromium opened on `place`, in `window`, or else in a
// window of its own. One that gets no window closes. Whether it got one.
fn host_opened(
    state: &Rc<State>,
    mt: MainThread,
    browser: &Browser,
    place: Place,
    window: Option<Rc<BrowserWindow>>,
) -> bool {
    let window = window.or_else(|| {
        let id = windows::open(state, mt, Some(place.clone()))?;
        state.windows.get(id)
    });
    let Some(window) = window else {
        browser.close(|_| {});
        return false;
    };
    host_as_requested(state, mt, &window, place, browser);
    true
}

/// Shows `browser` as `window`'s for `place`, in front if that is its
/// current place, with a placeholder and its favourites kept warm unless
/// `window` is a Mini Wren, and keeps the window as it is now.
fn host(
    state: &Rc<State>,
    mt: MainThread,
    window: &BrowserWindow,
    place: Place,
    browser: &Browser,
) {
    window.add(state, place, browser.clone());
    if !window.is_mini_wren() {
        placeholder::start(state, mt, browser);
        keep_warm::check_soon(state, browser);
    }
    if window.is_front(browser) {
        ipc::send_browser(state, window, browser);
        windows::update_title(state, window);
        commands::update_front_menu(state, mt);
    } else {
        ipc::send_tabs(state, window, browser);
    }
    windows::save(state, window);
}

// Shows a Browser Chromium opened or restored, as `host` does, in the
// state Chromium wants its window in.
pub(super) fn host_as_requested(
    state: &Rc<State>,
    mt: MainThread,
    window: &BrowserWindow,
    place: Place,
    browser: &Browser,
) {
    host(state, mt, window, place, browser);
    windows::start_as_requested(window, browser);
}
