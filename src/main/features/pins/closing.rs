// Closing a pin's tab, deleting a pin, and the tabs that let go of their
// pins as they do.

use super::*;

/// Closes the open pin's tabs in `browser`'s window, and the peek in front
/// of them, all or none, wherever in it they are, leaving the pin unopened.
/// Each page may ask first, and if one keeps its tab, every tab stays open
/// and the pin stays as it was.
/// The tabs keep their claims until they have gone (`end_broken` in
/// settle.rs), marked as closing.
pub fn close(state: &State, browser: &Browser, id: PinId) -> Result<(), String> {
    close_then(state, browser, id, || {})
}

/// Closes the open pin's tabs as `close` does, and calls `gone` once they
/// have all gone. It isn't called if a page keeps its tab, or if the pin
/// has no tabs open or they are closing already.
pub fn close_then(
    state: &State,
    browser: &Browser,
    id: PinId,
    gone: impl FnOnce() + 'static,
) -> Result<(), String> {
    let Some((browser, opening)) = open::opening_near(state, browser, id) else {
        return Ok(());
    };
    let browser = &browser;
    if opening.closing {
        return Ok(());
    }
    let tabs = opening.tabs();
    open::set_closing(state, browser, id, true);
    let kept = browser.clone();
    let roles = state.tabs.roles.clone();
    let started = tabs::closes::try_close_then(
        state,
        browser,
        &tabs,
        tabs::closes::CloseOptions::default(),
        move |result| {
            let Err(error) = result else {
                return gone();
            };
            roles.set_pin_closing(&kept, id, false);
            if error != Error::Cancelled {
                eprintln!("Wren could not close a pin's tabs: {error:?}");
            }
        },
    );
    if let Err(error) = started {
        open::set_closing(state, browser, id, false);
        return Err(error.to_string());
    }
    Ok(())
}

/// Closes the open tabs of every pin in `ids` in `browser`'s window, leaving
/// each pin unopened.
pub fn close_many(state: &State, browser: &Browser, ids: &[PinId]) -> Result<(), String> {
    for &id in ids {
        close(state, browser, id)?;
    }
    Ok(())
}

/// Deletes pin `id`, and what is in it, as the user asks, closing their
/// tabs in every window.
pub fn delete(state: &State, id: PinId) -> Result<(), String> {
    remove(state, id)?;
    analytics::record(state, Event::PinDeleted);
    Ok(())
}

/// Deletes every pin in `ids` (and what is in any folder), closing their tabs
/// in every window and broadcasting pins once after all mutations.
pub fn delete_many(state: &State, ids: &[PinId]) -> Result<(), String> {
    if ids.is_empty() {
        return Ok(());
    }
    let mut deleted = Vec::new();
    let mut count = 0;
    let mut result = Ok(());
    for &id in ids {
        match state.db.delete_pin(id) {
            Ok(gone) => {
                deleted.extend(gone);
                count += 1;
            }
            Err(error) => {
                result = Err(error);
                break;
            }
        }
    }
    if !deleted.is_empty() {
        close_where(state, &deleted, |_, _| true);
        crate::ipc::broadcast_pins(state);
    }
    for _ in 0..count {
        analytics::record(state, Event::PinDeleted);
    }
    result
}

// Takes pin `id` away, and what is in it, closing their tabs in every
// window. It counts nothing, as a pin that goes back to the list goes this
// way too, and is counted as unpinned.
pub(super) fn remove(state: &State, id: PinId) -> Result<(), String> {
    let deleted = state.db.delete_pin(id)?;
    close_where(state, &deleted, |_, _| true);
    crate::ipc::broadcast_pins(state);
    Ok(())
}

// Closes the tabs of `pins` in every Browser `closes` picks, each pin's
// all or none (`let_go`).
pub(super) fn close_where(
    state: &State,
    pins: &[PinId],
    closes: impl Fn(&BrowserWindow, &Browser) -> bool,
) {
    for window in state.windows.all() {
        for browser in window.browsers() {
            if !closes(&window, &browser) {
                continue;
            }
            let going: Vec<Vec<BrowserTab>> = open::openings(state, &browser)
                .into_iter()
                .filter(|opening| pins.contains(&opening.pin))
                .map(|opening| opening.tabs())
                .collect();
            let all: Vec<BrowserTab> = going.iter().flatten().copied().collect();
            if all.is_empty() {
                continue;
            }
            if going.len() > 1 {
                let all_with_peeks = tabs::with_peeks(state, &all);
                if let Err(error) = tabs::placeholder::stand_in(state, &browser, &all_with_peeks) {
                    eprintln!("Wren closed no pin's tabs: {error:?}");
                    for tab in all {
                        roles::release(state, tab);
                    }
                    continue;
                }
            }
            for tabs in going {
                let_go(state, &browser, tabs);
            }
        }
    }
}

// Closes the tabs of a pin that has gone from their Browser, or that could
// not open on them, all or none. Until they have closed they are leaving
// (`Role::Leaving`): no sidebar draws them, as they are no pin's and not the
// list's. One whose page may ask first is a tab of the list at once, to be
// seen while it asks. If a page keeps its tab, they all stay, as tabs of the
// list.
pub(super) fn let_go(state: &State, browser: &Browser, tabs: Vec<BrowserTab>) {
    for tab in &tabs {
        if tabs::may_ask_before_close(*tab) {
            roles::release(state, *tab);
        } else {
            roles::leave(state, *tab);
        }
    }
    let kept = tabs.clone();
    let roles = state.tabs.roles.clone();
    let started = tabs::closes::try_close_then(
        state,
        browser,
        &tabs,
        tabs::closes::CloseOptions::default(),
        move |result| {
            let Err(error) = result else {
                return;
            };
            for tab in kept.into_iter().filter(|tab| tab.browser().is_some()) {
                roles.release_tab(tab);
            }
            if error != Error::Cancelled {
                eprintln!("Wren could not close a pin's tabs: {error:?}");
            }
        },
    );
    if let Err(error) = started {
        eprintln!("Wren closed no pin's tabs: {error:?}");
        for tab in tabs {
            roles::release(state, tab);
        }
    }
}
