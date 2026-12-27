// The single pre-close gate for closing Chromium tabs, plus pending analytics
// tracking until Chromium confirms each tab has gone (`tabs::changed`).
//
// A tab asked to close may stay open if its page's "Leave site?" prompt
// cancels the close, so analytics and teardown run only after Chromium reports
// `ChangeKind::Tabs`. Every tab close in the app goes through `try_close` or
// `try_close_then`.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use wren::{Browser, BrowserTab, BrowserType, Error};

use crate::app::State;
use crate::features::analytics::{self, Event, TabFrom};
use crate::features::peeks;
use crate::features::pins;

/// Tabs asked to close by the user, and where from. One the user kept stays
/// here until it closes, unless it goes with its Browser (`forget_gone`).
#[derive(Clone, Default)]
pub(crate) struct Closes(Rc<RefCell<HashMap<BrowserTab, TabFrom>>>);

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
/// (such as opening a placeholder) fails synchronously, in which case `done`
/// is not called.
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
    if options.force || options.best_effort {
        let (first_error, failed) = close_each(&closing, |tab| {
            if options.force {
                tab.close_without_asking()
            } else {
                tab.close()
            }
        });
        if !failed.is_empty() {
            let mut asked = state.tabs.closes.0.borrow_mut();
            for tab in failed {
                asked.remove(&tab);
            }
        }
        done(first_error.map_or(Ok(()), Err));
    } else {
        let tracked: Vec<BrowserTab> = options.count.map_or_else(Vec::new, |_| tabs.to_vec());
        let closes = state.tabs.closes.clone();
        BrowserTab::close_all(&closing, move |result| {
            if result.is_err() && !tracked.is_empty() {
                let mut asked = closes.0.borrow_mut();
                for tab in tracked {
                    asked.remove(&tab);
                }
            }
            done(result);
        });
    }
    Ok(())
}

// Closes every item in `items` without stopping on the first error, returning
// the first error seen (if any) and every item whose close failed.
fn close_each<T: Copy, E>(
    items: &[T],
    mut close: impl FnMut(T) -> Result<(), E>,
) -> (Option<E>, Vec<T>) {
    let mut first_error = None;
    let mut failed = Vec::new();
    for &item in items {
        if let Err(error) = close(item) {
            failed.push(item);
            first_error.get_or_insert(error);
        }
    }
    (first_error, failed)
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

/// Listed tabs in `browser` outside `tab`'s row (the tab itself and its
/// split partner, if any).
pub fn others_for(state: &State, browser: &Browser, tab: BrowserTab) -> Vec<BrowserTab> {
    let row = super::with_split(tab);
    let listed = super::listed(state, browser);
    others_in(&listed, &row)
}

/// Listed tabs in `browser` below `tab`'s row (after `tab` and its split
/// partner, if any).
pub fn below_for(state: &State, browser: &Browser, tab: BrowserTab) -> Vec<BrowserTab> {
    let row = super::with_split(tab);
    let listed = super::listed(state, browser);
    below_in(&listed, &row)
}

/// Closes every listed tab in `browser` except `tab`'s row, best-effort.
pub fn close_others(state: &State, browser: &Browser, tab: BrowserTab) -> Result<(), Error> {
    let others = others_for(state, browser, tab);
    try_close(state, browser, &others, CloseOptions::best_effort())
}

/// Closes every listed tab below `tab`'s row in `browser`, best-effort.
pub fn close_below(state: &State, browser: &Browser, tab: BrowserTab) -> Result<(), Error> {
    let below = below_for(state, browser, tab);
    try_close(state, browser, &below, CloseOptions::best_effort())
}

/// Closes `tab` and the other tab of its split, if it is in one: its row,
/// closing whole or not at all.
pub fn close_row(
    state: &State,
    browser: &Browser,
    tab: BrowserTab,
    from: TabFrom,
) -> Result<(), Error> {
    let row = super::with_split(tab);
    try_close(state, browser, &row, CloseOptions::counted(from))
}

fn others_in<T: Copy + PartialEq>(listed: &[T], row: &[T]) -> Vec<T> {
    listed
        .iter()
        .copied()
        .filter(|each| !row.contains(each))
        .collect()
}

fn below_in<T: Copy + PartialEq>(listed: &[T], row: &[T]) -> Vec<T> {
    listed
        .iter()
        .rposition(|each| row.contains(each))
        .map_or_else(Vec::new, |last| listed[last + 1..].to_vec())
}

/// Clears the tab list: closes every listed tab except those currently shown
/// (the active tab, its split partner, and any backing tabs behind an active
/// peek), or those shown listed tabs when they are the only listed tabs. Pins
/// and placeholders stay.
pub fn clear(state: &State, browser: &Browser) -> Result<(), Error> {
    let shown = super::shown(state, browser);
    let tabs = super::listed(state, browser);
    let others = others_in(&tabs, &shown);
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
        analytics::record(state, Event::TabClosed { from });
    }
}

/// A Browser closed: drop pending tab close counts for tabs that went with it.
pub fn forget_gone(state: &State) {
    take_gone(state);
}

fn take_gone(state: &State) -> Vec<TabFrom> {
    let tracked: Vec<BrowserTab> = state.tabs.closes.0.borrow().keys().copied().collect();
    let closed: Vec<BrowserTab> = tracked
        .into_iter()
        .filter(|tab| tab.browser().is_none())
        .collect();
    if closed.is_empty() {
        return Vec::new();
    }
    let mut map = state.tabs.closes.0.borrow_mut();
    closed
        .into_iter()
        .filter_map(|tab| map.remove(&tab))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn close_each_visits_remaining_tabs_after_error_and_reports_failures() {
        let mut closed = Vec::new();
        let (first_error, failed) = close_each(&[1, 2, 3, 4], |tab| match tab {
            2 => Err("two"),
            4 => Err("four"),
            other => {
                closed.push(other);
                Ok(())
            }
        });
        assert_eq!(closed, vec![1, 3]);
        assert_eq!(first_error, Some("two"));
        assert_eq!(failed, vec![2, 4]);
    }

    #[test]
    fn others_and_below_treat_a_split_as_one_row() {
        let listed = [1, 2, 3, 4, 5];
        assert_eq!(others_in(&listed, &[2, 3]), vec![1, 4, 5]);
        assert_eq!(below_in(&listed, &[2, 3]), vec![4, 5]);
        assert_eq!(below_in(&listed, &[4, 5]), Vec::<i32>::new());
        assert_eq!(below_in(&listed, &[99]), Vec::<i32>::new());
    }
}
