// The single pre-close gate for closing Chromium tabs.
//
// A tab asked to close may stay open if its page's "Leave site?" prompt
// cancels the close, so teardown runs only after Chromium reports
// `ChangeKind::Tabs`. Every tab close in the app goes through `try_close` or
// `try_close_then`.

use wren::{Browser, BrowserTab, Error};

use crate::app::State;
use crate::features::peeks;
use crate::features::pins;

/// How a tab-close request runs before and during Chromium's close.
#[derive(Clone, Copy, Debug)]
pub struct CloseOptions {
    /// Close without asking `beforeunload` (`tab.close_without_asking()`),
    /// for app-owned tabs such as failed recreation rollbacks, and a tab whose
    /// page has agreed to leave already (`pins::hand_over`). Overrides
    /// `best_effort`.
    pub force: bool,
    /// Close each tab independently (`tab.close()`) instead of all-or-nothing
    /// (`BrowserTab::close_all`), so one page's "Leave site?" does not block
    /// the rest. Used for bulk closes (Clear, Archive, Close Other Tabs).
    pub best_effort: bool,
    /// Include any peek sitting in front of each closing tab. True by default;
    /// false when recreating tabs in another profile so any peek left behind
    /// is promoted to a listed tab instead of closed.
    pub with_peeks: bool,
}

impl Default for CloseOptions {
    fn default() -> Self {
        Self {
            force: false,
            best_effort: false,
            with_peeks: true,
        }
    }
}

impl CloseOptions {
    /// Bulk close where one page keeping its tab does not block others.
    pub fn best_effort() -> Self {
        Self {
            best_effort: true,
            ..Self::default()
        }
    }

    /// Close without asking `beforeunload`, for internal app teardown
    /// (rolling back half-created tabs).
    pub fn forced() -> Self {
        Self {
            force: true,
            ..Self::default()
        }
    }
}

/// Requests Chromium to close `tabs` according to `options`. Logs any
/// unexpected error.
pub fn try_close(state: &State, tabs: &[BrowserTab], options: CloseOptions) {
    try_close_then(state, tabs, options, |result| {
        if let Err(error) = result
            && error != Error::Cancelled
        {
            eprintln!("Wren could not close tabs: {error:?}");
        }
    });
}

/// Requests Chromium to close `tabs`, and any peek in front of them,
/// according to `options`, calling `done` once Chromium finishes (or cancels
/// via `beforeunload`). Their Browser stays, as it keeps its placeholder.
pub fn try_close_then(
    state: &State,
    tabs: &[BrowserTab],
    options: CloseOptions,
    done: impl FnOnce(Result<(), Error>) + 'static,
) {
    if tabs.is_empty() {
        return done(Ok(()));
    }
    let closing = if options.with_peeks {
        with_peeks(state, tabs)
    } else {
        tabs.to_vec()
    };
    if options.force || options.best_effort {
        done(close_each(&closing, |tab| {
            if options.force {
                tab.close_without_asking()
            } else {
                tab.close()
            }
        }));
    } else {
        BrowserTab::close_all(&closing, done);
    }
}

// Closes every item in `items` without stopping on the first error, which it
// returns.
fn close_each<T: Copy, E>(items: &[T], mut close: impl FnMut(T) -> Result<(), E>) -> Result<(), E> {
    let mut result = Ok(());
    for &item in items {
        result = result.and(close(item));
    }
    result
}

/// Closes an active `tab` (such as from ⌘W) according to its role: peeks close
/// via `peeks::close`, pin tabs close all tabs of their pin via `pins::close`,
/// and listed tabs close via `try_close`.
pub fn close_active(state: &State, browser: &Browser, tab: BrowserTab) -> Result<(), String> {
    if super::roles::behind(state, tab).is_some() {
        return peeks::close(state, tab);
    }
    close_active_then(state, browser, tab, || {})
}

/// Closes an active non-peek `tab` according to its role and calls `gone` once
/// Chromium confirms it closed (skipped if `beforeunload` keeps the tab).
pub fn close_active_then(
    state: &State,
    browser: &Browser,
    tab: BrowserTab,
    gone: impl FnOnce() + 'static,
) -> Result<(), String> {
    match super::roles::pin_of(state, tab) {
        Some(pin) => pins::close_then(state, browser, pin, gone),
        None => {
            try_close_then(
                state,
                &[tab],
                CloseOptions::default(),
                move |result| match result {
                    Ok(()) => gone(),
                    Err(Error::Cancelled) => {}
                    Err(error) => eprintln!("Wren could not close tabs: {error:?}"),
                },
            );
            Ok(())
        }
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
pub fn close_others(state: &State, browser: &Browser, tab: BrowserTab) {
    let others = others_for(state, browser, tab);
    try_close(state, &others, CloseOptions::best_effort());
}

/// Closes every listed tab below `tab`'s row in `browser`, best-effort.
pub fn close_below(state: &State, browser: &Browser, tab: BrowserTab) {
    let below = below_for(state, browser, tab);
    try_close(state, &below, CloseOptions::best_effort());
}

/// Closes `tab` and the other tab of its split, if it is in one: its row,
/// closing whole or not at all.
pub fn close_row(state: &State, tab: BrowserTab) {
    let row = super::with_split(tab);
    try_close(state, &row, CloseOptions::default());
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
/// and the placeholder stay.
pub fn clear(state: &State, browser: &Browser) {
    let shown = super::shown(state, browser);
    let tabs = super::listed(state, browser);
    let others = others_in(&tabs, &shown);
    try_close(
        state,
        if others.is_empty() { &tabs } else { &others },
        CloseOptions::best_effort(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn close_each_visits_remaining_tabs_after_error() {
        let mut closed = Vec::new();
        let result = close_each(&[1, 2, 3, 4], |tab| match tab {
            2 => Err("two"),
            4 => Err("four"),
            other => {
                closed.push(other);
                Ok(())
            }
        });
        assert_eq!(closed, vec![1, 3]);
        assert_eq!(result, Err("two"));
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
