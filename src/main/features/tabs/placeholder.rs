// The hidden New Tab page a Browser has while it has no tabs. Chromium
// closes a Browser with its last tab, but a window keeps its Browser: where a
// Browser would have none, a New Tab page stands in. The page neither lists
// nor shows it. It closes once a tab opens beside it, and is a tab like any
// other once it leaves the New Tab page. Chromium keeps it in the session as
// any tab; its persistent ID, in the Browser's session tag (windows/window/tag.rs),
// says which tab it is after a restore (`adopt`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use wren::{Browser, BrowserTab, Error, Profile};

use super::is_new_tab;
use super::roles::{self, Role};
use crate::app::State;
use crate::features::windows::Tag;

/// The tabs each placeholder stands in for, which are closing as it opens.
/// Which tab is a placeholder is its role (roles.rs).
#[derive(Default)]
pub(crate) struct Placeholder(RefCell<HashMap<BrowserTab, Vec<BrowserTab>>>);

/// Whether `tab` stands in for its Browser's tabs.
pub fn is_placeholder(state: &State, tab: BrowserTab) -> bool {
    roles::of(state, tab) == Role::Placeholder
}

/// Whether the Browser has a tab of its own: one that is not a placeholder.
pub fn has_tabs(state: &State, browser: &Browser) -> bool {
    super::all(browser)
        .into_iter()
        .any(|tab| !is_placeholder(state, tab))
}

/// Before `closing` close: if they are all the Browser has, a placeholder
/// opens to stand in for them, so the Browser stays. A tab that is closing
/// already (`is_going`) is not one the Browser has.
pub fn stand_in(state: &State, browser: &Browser, closing: &[BrowserTab]) -> Result<(), Error> {
    open_for(state, browser, closing, true)
}

/// As `stand_in`, but behind the tab shown, which stays shown: for tabs
/// whose pages may ask before they close, which Chromium shows as each
/// asks, and then the placeholder once they have gone.
pub fn stand_in_behind(
    state: &State,
    browser: &Browser,
    closing: &[BrowserTab],
) -> Result<(), Error> {
    open_for(state, browser, closing, false)
}

// Opens a placeholder for `closing` if they are all the Browser has, shown
// if `activate`.
fn open_for(
    state: &State,
    browser: &Browser,
    closing: &[BrowserTab],
    activate: bool,
) -> Result<(), Error> {
    if super::all(browser)
        .iter()
        .all(|tab| closing.contains(tab) || is_going(state, *tab))
    {
        hold(state, browser.add_tab("", None, activate)?, closing);
    }
    Ok(())
}

/// Makes a Browser of `profile` with no tab of its own: Chromium's first
/// one, on the New Tab page, is its placeholder.
pub fn create_browser(
    state: &Rc<State>,
    profile: &Profile,
    done: impl FnOnce(Result<Browser, Error>) + 'static,
) {
    let weak = Rc::downgrade(state);
    profile.create_browser("", move |result| {
        if let Ok(browser) = &result
            && let Some(state) = weak.upgrade()
        {
            for tab in super::all(browser) {
                hold(&state, tab, &[]);
            }
        }
        done(result);
    });
}

/// A Browser Chromium opened (a restored one) takes back the placeholder
/// its tag names, if that tab came back, still on the New Tab page. A tab
/// reopened from an earlier launch has a new ID, and comes back as a tab of
/// its own.
pub fn adopt(state: &State, browser: &Browser) {
    let Some(id) = Tag::of(browser).placeholder else {
        return;
    };
    let found = super::all(browser)
        .into_iter()
        .find(|tab| tab.persistent_id() == id && is_new_tab(&tab.url()));
    match found {
        Some(tab) => hold(state, tab, &[]),
        None => Tag::update(browser, |tag| tag.placeholder = None),
    }
}

/// Keeps the Browser's placeholder as its tabs change: it closes once a tab
/// opens beside it (not one it stands in for, which close as it opens, nor
/// one closing already), and is a tab like any other once it leaves the New
/// Tab page. It stays hidden as it closes; one that has closed is forgotten.
pub fn settle(state: &State, browser: &Browser) {
    // Most often none is held, and the Browser's tabs need not be read.
    if state.tabs.placeholder.0.borrow().is_empty() {
        return;
    }
    let tabs = super::all(browser);
    let keys: Vec<BrowserTab> = state.tabs.placeholder.0.borrow().keys().copied().collect();
    let gone: Vec<BrowserTab> = keys
        .into_iter()
        .filter(|tab| tab.browser().is_none())
        .collect();
    let held: Vec<(BrowserTab, Vec<BrowserTab>)> = {
        let mut held = state.tabs.placeholder.0.borrow_mut();
        for tab in gone {
            held.remove(&tab);
        }
        held.iter()
            .filter(|(tab, _)| tabs.contains(tab))
            .map(|(tab, closing)| (*tab, closing.clone()))
            .collect()
    };
    for (tab, closing) in held {
        if !is_new_tab(&tab.url()) {
            state.tabs.placeholder.0.borrow_mut().remove(&tab);
            roles::release(state, tab);
            Tag::update(browser, |tag| tag.placeholder = None);
        } else if tabs
            .iter()
            .any(|other| *other != tab && !closing.contains(other) && !is_going(state, *other))
        {
            Tag::update(browser, |tag| tag.placeholder = None);
            let _ = super::closes::try_close(
                state,
                browser,
                &[tab],
                super::closes::CloseOptions::forced(),
            );
        }
    }
}

// Whether `tab` is closing for its pin: one that is leaving, as its pin has
// gone, or a pin's whose tabs the user closed (`pins::close`). Such a close
// is asked of Chromium and comes later, so the tab is still among its
// Browser's meanwhile. If a page keeps the tab, it is no longer going, and
// the placeholder closes as the tabs next change.
fn is_going(state: &State, tab: BrowserTab) -> bool {
    match roles::of(state, tab) {
        Role::Leaving => true,
        Role::Pin(claim) => claim.closing,
        Role::Listed | Role::Placeholder | Role::Peek { .. } => false,
    }
}

// Makes `tab` its Browser's placeholder, standing in for `closing`.
fn hold(state: &State, tab: BrowserTab, closing: &[BrowserTab]) {
    roles::hold(state, tab);
    state
        .tabs
        .placeholder
        .0
        .borrow_mut()
        .insert(tab, closing.to_vec());
    if let Some(browser) = tab.browser() {
        Tag::update(&browser, |tag| tag.placeholder = Some(tab.persistent_id()));
    }
}
