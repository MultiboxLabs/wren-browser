// Closing the tabs the user closes, each as its kind of tab closes, and
// counting them. A tab asked to close may stay, as its page's "Leave site?"
// prompt lets the user keep it, and Chromium does not say when it does. So a
// close is counted only once the tab has gone.

use std::cell::RefCell;
use std::collections::HashMap;

use wren::{Browser, BrowserTab, Error};

use crate::app::State;
use crate::features::analytics::{Event, TabFrom};
use crate::features::peeks;
use crate::features::pins;

/// The tabs asked to close, and where from. One the user kept stays here,
/// and counts as it closes, unless it goes with its Browser.
#[derive(Default)]
pub(crate) struct Closes(RefCell<HashMap<BrowserTab, TabFrom>>);

/// Closes `tab` of `browser` as the user asked from `from`, as Close Tab
/// does. A peek closes alone, as its Close button closes it, and goes back
/// into where it came from as it does (peeks/). A pin's tab closes with the
/// rest of the pin's, if it is a split's, and leaves the pin unopened. Any
/// other tab closes alone.
pub fn close_as_asked(
    state: &State,
    browser: &Browser,
    tab: BrowserTab,
    from: TabFrom,
) -> Result<(), String> {
    if super::roles::behind(state, tab).is_some() {
        return peeks::close(state, tab);
    }
    close_then(state, browser, tab, from, || {})
}

/// Closes `tab` of `browser`, any tab but a peek, as `close_as_asked` does,
/// and calls `gone` once it has gone. A page that keeps its tab, as a
/// "Leave site?" can, keeps `gone` from being called.
pub fn close_then(
    state: &State,
    browser: &Browser,
    tab: BrowserTab,
    from: TabFrom,
    gone: impl FnOnce() + 'static,
) -> Result<(), String> {
    match super::roles::pin_of(state, tab) {
        Some(pin) => pins::close_then(state, browser, pin, gone),
        None => close_together_then(state, browser, &[tab], from, gone)
            .map_err(|error| error.to_string()),
    }
}

/// Whether closing `tab` may show its page's "Leave site?" prompt, where the
/// user can keep the tab. Otherwise a tab asked to close does close.
pub fn may_ask_before_close(tab: BrowserTab) -> bool {
    tab.state().is_ok_and(|state| state.may_ask_before_close)
}

/// Closes `tabs` and the peek in front of each without recording analytics.
/// When they are all the Browser has, a placeholder stands in for them so the
/// Browser stays (`placeholder`).
pub fn close_uncounted(state: &State, browser: &Browser, tabs: &[BrowserTab]) -> Result<(), Error> {
    let tabs = with_peeks(state, tabs);
    super::placeholder::stand_in(state, browser, &tabs)?;
    for tab in tabs {
        tab.close()?;
    }
    Ok(())
}

/// `tabs`, then the peek in front of each that has one (roles.rs): what
/// closes when the person closes `tabs`, as a peek has no row of its own to
/// be closed from. A peek whose tab behind closes some other way, such as
/// its page closing itself, becomes a tab of the list instead (peeks/).
pub fn with_peeks(state: &State, tabs: &[BrowserTab]) -> Vec<BrowserTab> {
    let peeks = tabs
        .iter()
        .filter_map(|tab| super::roles::peek_of(state, *tab));
    tabs.iter().copied().chain(peeks).collect()
}

/// Clears the list: closes its tabs but the active one, or the active one
/// when it is the only one. The placeholder stays, and so do the pins'
/// tabs, as neither is the list's.
pub fn clear(state: &State, browser: &Browser) -> Result<(), Error> {
    let active = browser.active_tab();
    let tabs = super::listed(state, browser);
    let others: Vec<_> = tabs
        .iter()
        .copied()
        .filter(|tab| Some(*tab) != active)
        .collect();
    close_uncounted(
        state,
        browser,
        if others.is_empty() { &tabs } else { &others },
    )
}

/// Closes `tab` as the user asked from `from` (`close_uncounted` + analytics).
pub fn close(
    state: &State,
    browser: &Browser,
    tab: BrowserTab,
    from: TabFrom,
) -> Result<(), Error> {
    close_uncounted(state, browser, &[tab])?;
    state.tabs.closes.0.borrow_mut().insert(tab, from);
    Ok(())
}

/// Closes `tabs` together as the user asked from `from`, and the peek in
/// front of each, all or none: if one's page keeps its tab, they all stay,
/// as a split's two do. Only `tabs` count as closed by the user.
pub fn close_together(
    state: &State,
    browser: &Browser,
    tabs: &[BrowserTab],
    from: TabFrom,
) -> Result<(), Error> {
    close_together_then(state, browser, tabs, from, || {})
}

/// Closes `tabs` together as `close_together` does, and calls `gone` once
/// they have all gone. A page that keeps its tab keeps `gone` from being
/// called.
pub fn close_together_then(
    state: &State,
    browser: &Browser,
    tabs: &[BrowserTab],
    from: TabFrom,
    gone: impl FnOnce() + 'static,
) -> Result<(), Error> {
    let closing = with_peeks(state, tabs);
    super::placeholder::stand_in(state, browser, &closing)?;
    {
        let mut asked = state.tabs.closes.0.borrow_mut();
        for tab in tabs {
            asked.insert(*tab, from);
        }
    }
    BrowserTab::close_all(&closing, move |result| match result {
        Ok(()) => gone(),
        Err(Error::Cancelled) => {}
        Err(error) => eprintln!("Wren could not close tabs: {error:?}"),
    });
    Ok(())
}

/// Counts the tabs asked to close that have gone.
pub fn settle(state: &State) {
    for from in take_gone(state) {
        state.analytics.record(Event::TabClosed { from });
    }
}

/// A Browser closed: the tabs that went with it are not counted, as no one
/// asked for each of them to close.
pub fn forget_gone(state: &State) {
    take_gone(state);
}

// Takes the tabs asked to close that have gone, and answers where from.
fn take_gone(state: &State) -> Vec<TabFrom> {
    let mut gone = Vec::new();
    state.tabs.closes.0.borrow_mut().retain(|tab, from| {
        let open = tab.browser().is_some();
        if !open {
            gone.push(*from);
        }
        open
    });
    gone
}
