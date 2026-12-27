// Closing a pin's tab, deleting a pin, and the tabs that let go of their
// pins as they do.

use super::*;

/// Closes the open pin's tabs in `browser`'s window, and the peek in front
/// of them, all or none, wherever in it they are, leaving the pin unopened. Each page may ask first, and
/// if one keeps its tab, every tab stays open and the pin stays as it was.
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
    let open = tabs::with_peeks(state, &opening.tabs());
    tabs::placeholder::stand_in(state, browser, &open).map_err(|error| error.to_string())?;
    open::set_closing(state, browser, id, true);
    let kept = browser.clone();
    let roles = state.tabs.roles.clone();
    BrowserTab::close_all(&open, move |result| {
        let Err(error) = result else {
            return gone();
        };
        roles.set_pin_closing(&kept, id, false);
        if error != Error::Cancelled {
            eprintln!("Wren could not close a pin's tabs: {error:?}");
        }
    });
    Ok(())
}

/// Deletes pin `id`, and what is in it, as the user asks, closing their
/// tabs in every window.
pub fn delete(state: &State, id: PinId) -> Result<(), String> {
    remove(state, id)?;
    state.analytics.record(Event::PinDeleted);
    Ok(())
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
            if let Err(error) = tabs::placeholder::stand_in(state, &browser, &all) {
                eprintln!("Wren closed no pin's tabs: {error:?}");
                for tab in all {
                    roles::release(state, tab);
                }
                continue;
            }
            for tabs in going {
                let_go(state, tabs);
            }
        }
    }
}

// Closes the tabs of a pin that has gone from their Browser, all or none.
// Until they have closed they are leaving (`Role::Leaving`): no sidebar
// draws them, as their pin has no row and they are not the list's. One
// whose page may ask first is a tab of the list at once, to be seen while
// it asks. If a page keeps its tab, they all stay, as tabs of the list.
fn let_go(state: &State, tabs: Vec<BrowserTab>) {
    for tab in &tabs {
        if tabs::may_ask_before_close(*tab) {
            roles::release(state, *tab);
        } else {
            roles::leave(state, *tab);
        }
    }
    let kept = tabs.clone();
    let roles = state.tabs.roles.clone();
    BrowserTab::close_all(&tabs, move |result| {
        let Err(error) = result else {
            return;
        };
        for tab in kept.into_iter().filter(|tab| tab.browser().is_some()) {
            roles.release_tab(tab);
        }
        if error != Error::Cancelled {
            eprintln!("Wren could not close a pin's tabs: {error:?}");
        }
    });
}
