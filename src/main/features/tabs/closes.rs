// The single pre-close gate for closing Chromium tabs, plus pending analytics
// tracking until Chromium confirms each tab has gone (`tabs::changed`).
//
// A tab asked to close may stay open if its page's "Leave site?" prompt
// cancels the close, so analytics and teardown run only after Chromium reports
// `ChangeKind::Tabs`. Every tab close in the app goes through `try_close` or
// `try_close_then`.

use std::cell::RefCell;
use std::collections::HashMap;

use wren::{Browser, BrowserTab, BrowserType, Error};

use crate::app::State;
use crate::features::analytics::{Event, TabFrom};
use crate::features::peeks;
use crate::features::pins;

/// Tabs asked to close by the user, and where from. One the user kept stays
/// here until it closes, unless it goes with its Browser (`forget_gone`).
#[derive(Default)]
pub(crate) struct Closes(RefCell<HashMap<BrowserTab, TabFrom>>);

/// How a tab-close request runs before and during Chromium's close.
#[derive(Clone, Copy, Debug)]
pub struct CloseOptions {
    /// Close without asking `beforeunload` (`tab.close_without_asking()`),
    /// for app-owned tabs such as hidden placeholders or failed recreation
    /// rollbacks. Overrides `best_effort`.
    pub force: bool,
    /// Close each tab independently (`tab.close()`) instead of all-or-nothing
    /// (`BrowserTab::close_all`), so one page's "Leave site?" does not block
    /// the rest. Used for bulk closes (Clear, Archive, Close Other Tabs).
    pub best_effort: bool,
    /// Include any peek sitting in front of each closing tab. True by default;
    /// false when recreating tabs in another profile so any peek left behind
    /// is promoted to a listed tab instead of closed.
    pub with_peeks: bool,
    /// Open any stand-in placeholder behind the active tab so Chromium shows
    /// the closing tab while asking `beforeunload`.
    pub keep_active_on_prompt: bool,
    /// Record `Event::TabClosed { from }` once Chromium confirms each tab closed.
    pub count: Option<TabFrom>,
}

impl Default for CloseOptions {
    fn default() -> Self {
        Self {
            force: false,
            best_effort: false,
            with_peeks: true,
            keep_active_on_prompt: false,
            count: None,
        }
    }
}

impl CloseOptions {
    /// Atomic user-initiated close counted in analytics under `from`.
    pub fn counted(from: TabFrom) -> Self {
        Self {
            count: Some(from),
            ..Self::default()
        }
    }

    /// Bulk uncounted close where one page keeping its tab does not block others.
    pub fn best_effort() -> Self {
        Self {
            best_effort: true,
            ..Self::default()
        }
    }

    /// Uncounted close without asking `beforeunload`, for internal app teardown
    /// (closing a hidden placeholder or rolling back half-created tabs).
    pub fn forced() -> Self {
        Self {
            force: true,
            ..Self::default()
        }
    }
}

/// Requests Chromium to close `tabs` in `browser` according to `options`.
/// Logs any unexpected async error from `BrowserTab::close_all`.
pub fn try_close(
    state: &State,
    browser: &Browser,
    tabs: &[BrowserTab],
    options: CloseOptions,
) -> Result<(), Error> {
    try_close_then(state, browser, tabs, options, |result| {
        if let Err(error) = result
            && error != Error::Cancelled
        {
            eprintln!("Wren could not close tabs: {error:?}");
        }
    })
}

/// Requests Chromium to close `tabs` in `browser` according to `options`,
/// calling `done` once Chromium finishes (or cancels via `beforeunload`).
///
/// Handles peek expansion, Normal-Browser stand-in placeholders and pending
/// analytics tracking in one place. Returns `Err` only if pre-close setup
/// (such as opening a placeholder) or a `best_effort` `tab.close()` fails
/// synchronously, in which case `done` is not called.
pub fn try_close_then(
    state: &State,
    browser: &Browser,
    tabs: &[BrowserTab],
    options: CloseOptions,
    done: impl FnOnce(Result<(), Error>) + 'static,
) -> Result<(), Error> {
    if tabs.is_empty() {
        done(Ok(()));
        return Ok(());
    }
    let closing = if options.with_peeks {
        with_peeks(state, tabs)
    } else {
        tabs.to_vec()
    };
    if browser.browser_type() == BrowserType::Normal {
        if options.keep_active_on_prompt {
            super::placeholder::stand_in_behind(state, browser, &closing)?;
        } else {
            super::placeholder::stand_in(state, browser, &closing)?;
        }
    }
    if let Some(from) = options.count {
        let mut asked = state.tabs.closes.0.borrow_mut();
        for tab in tabs {
            asked.insert(*tab, from);
        }
    }
    if options.force {
        for tab in closing {
            tab.close_without_asking()?;
        }
        done(Ok(()));
    } else if options.best_effort {
        for tab in closing {
            tab.close()?;
        }
        done(Ok(()));
    } else {
        BrowserTab::close_all(&closing, done);
    }
    Ok(())
}

/// Closes an active `tab` (such as from ⌘W) according to its role: peeks close
/// via `peeks::close`, pin tabs close all tabs of their pin via `pins::close`,
/// and listed tabs close via `try_close`.
pub fn close_active(
    state: &State,
    browser: &Browser,
    tab: BrowserTab,
    from: TabFrom,
) -> Result<(), String> {
    if super::roles::behind(state, tab).is_some() {
        return peeks::close(state, tab);
    }
    close_active_then(state, browser, tab, from, || {})
}

/// Closes an active non-peek `tab` according to its role and calls `gone` once
/// Chromium confirms it closed (skipped if `beforeunload` keeps the tab).
pub fn close_active_then(
    state: &State,
    browser: &Browser,
    tab: BrowserTab,
    from: TabFrom,
    gone: impl FnOnce() + 'static,
) -> Result<(), String> {
    match super::roles::pin_of(state, tab) {
        Some(pin) => pins::close_then(state, browser, pin, gone),
        None => try_close_then(
            state,
            browser,
            &[tab],
            CloseOptions::counted(from),
            move |result| match result {
                Ok(()) => gone(),
                Err(Error::Cancelled) => {}
                Err(error) => eprintln!("Wren could not close tabs: {error:?}"),
            },
        )
        .map_err(|error| error.to_string()),
    }
}

/// Whether closing `tab` may show its page's "Leave site?" prompt, where the
/// user can keep the tab. Otherwise a tab asked to close does close.
pub fn may_ask_before_close(tab: BrowserTab) -> bool {
    tab.state().is_ok_and(|state| state.may_ask_before_close)
}

/// `tabs`, followed by the peek in front of each that has one (roles.rs).
/// A peek has no sidebar row of its own, so closing its backing tab closes it;
/// if the backing tab closes another way, `peeks::settle` promotes the peek to
/// a listed tab instead.
pub fn with_peeks(state: &State, tabs: &[BrowserTab]) -> Vec<BrowserTab> {
    let peeks = tabs
        .iter()
        .filter_map(|tab| super::roles::peek_of(state, *tab));
    tabs.iter().copied().chain(peeks).collect()
}

/// Clears the tab list: closes every listed tab except the active one, or the
/// active one when it is the only listed tab. Pins and placeholders stay.
pub fn clear(state: &State, browser: &Browser) -> Result<(), Error> {
    let active = browser.active_tab();
    let tabs = super::listed(state, browser);
    let others: Vec<_> = tabs
        .iter()
        .copied()
        .filter(|tab| Some(*tab) != active)
        .collect();
    try_close(
        state,
        browser,
        if others.is_empty() { &tabs } else { &others },
        CloseOptions::best_effort(),
    )
}

/// Counts the tabs asked to close that have gone (`tabs::changed`).
pub fn settle(state: &State) {
    for from in take_gone(state) {
        state.analytics.record(Event::TabClosed { from });
    }
}

/// A Browser closed: drop pending tab close counts for tabs that went with it.
pub fn forget_gone(state: &State) {
    take_gone(state);
}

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
