// A peek that comes back to where it left from, as a login does: a pin's page
// goes to another origin to sign in, which Wren sends to a peek
// (navigation.rs), and the site sends the peek back signed in. The page behind
// was leaving, and is still signed out, so the peek takes its place as the
// pin's tab, live, and the tab behind closes.
//
// Only a peek that Wren opened for such a navigation does. One the page opened
// itself stays a peek, as the page behind meant to keep its place.
//
// The window's page is told that a peek on show has returned (ipc/tabs.rs). It
// grows the peek to fill the tab once its new page has drawn, and then asks for
// the place (`take_place`), so nothing flickers. A peek not on show takes it at
// once (`take_places_unseen`).

use wren::{Browser, BrowserTab, NavigationRequest};

use super::{can_have_peek, navigation, opens_peeks};
use crate::app::State;
use crate::features::pins;
use crate::features::tabs::{self, roles};

/// Notes that the page of `request`'s tab is leaving for a peek, by the
/// request that the peek is opened for. A tab that gets no peek for it, such
/// as one that has a peek already, is not noted.
pub(super) fn note_leaving(state: &State, request: &NavigationRequest) {
    let tab = request.tab;
    if opens_peeks(state, tab) && can_have_peek(state, tab) {
        state.peeks.left.borrow_mut().insert(tab, request.id);
    }
}

/// The tab behind peek `tab`, if Wren opened the peek as that tab's page left.
pub(super) fn left_from(state: &State, tab: BrowserTab) -> Option<BrowserTab> {
    let behind = roles::behind(state, tab)?;
    let left = *state.peeks.left.borrow().get(&behind)?;
    (tab.state().ok()?.opened_for_request == Some(left)).then_some(behind)
}

// The tab behind peek `tab`, if the peek left that tab's page and is back on its
// origin, to take its place. None for a side of a split, whose other side would
// lose its partner.
fn returned_to(state: &State, tab: BrowserTab) -> Option<BrowserTab> {
    left_from(state, tab).filter(|behind| {
        roles::pin_of(state, *behind).is_some()
            && tabs::split_of(*behind).is_none()
            && navigation::is_same_origin(&behind.url(), &tab.url())
    })
}

/// Whether `tab` is a peek that has returned to where it left from, and is to
/// take the place of the tab behind it.
pub fn has_returned(state: &State, tab: BrowserTab) -> bool {
    returned_to(state, tab).is_some()
}

/// Gives peek `tab`, which has returned, the pin of the tab behind it, which
/// closes, as the window's page asks once the peek fills the tab. It fails if
/// the peek has gone elsewhere meanwhile, and it stays a peek.
pub fn take_place(state: &State, tab: BrowserTab) -> Result<(), String> {
    let behind = returned_to(state, tab).ok_or("That peek is not back where it left from.")?;
    pins::hand_over(state, behind, tab)
}

/// Gives each of `browser`'s peeks that has returned, and is not its active
/// tab, its place at once, as nobody sees it. Whether any took one.
pub(super) fn take_places_unseen(state: &State, browser: &Browser) -> bool {
    let active = browser.active_tab();
    let mut changed = false;
    for (tab, _) in roles::peeks(state, browser) {
        if active == Some(tab) || !has_returned(state, tab) {
            continue;
        }
        match take_place(state, tab) {
            Ok(()) => changed = true,
            Err(error) => eprintln!("Wren could not give a peek its pin: {error}"),
        }
    }
    changed
}

/// Forgets the tabs that have closed since their pages left.
pub(super) fn forget_closed(state: &State) {
    let tabs: Vec<BrowserTab> = state.peeks.left.borrow().keys().copied().collect();
    for tab in tabs.into_iter().filter(|tab| tab.browser().is_none()) {
        state.peeks.left.borrow_mut().remove(&tab);
    }
}
