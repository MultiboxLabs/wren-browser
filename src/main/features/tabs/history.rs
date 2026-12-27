// A tab's own history: the pages its Back and Forward buttons lead to, which
// each lists, and going to one of them, in the tab or in a copy of it. Go
// Back itself, one page at a time, is back.rs.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use serde::Deserialize;
use ts_rs::TS;
use wren::{BrowserTab, NavigationEntry, NavigationEntryID, NavigationHistory};

use crate::app::State;
use crate::features::windows::BrowserWindow;

use super::{back, roles, rows};

/// Which way from the page a tab is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Way {
    Back,
    Forward,
}

/// Where a page of a tab's history opens: in the tab, or in a copy of it
/// after it, shown or behind the active tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum OpenIn {
    /// The tab itself.
    Current,
    /// A copy of the tab after it, shown.
    NewTab,
    /// A copy of the tab after it, behind the active tab.
    BackgroundTab,
}

/// A page Back or Forward leads to.
pub struct Page {
    /// Its entry in the tab's history; None for the page of the tab that
    /// opened this one, which Go Back returns to (back.rs).
    pub entry: Option<NavigationEntryID>,
    pub title: String,
    pub url: String,
    /// Its favicon, a PNG, if Chromium knows it.
    pub favicon: Option<Vec<u8>>,
}

/// Hands `done` the pages `way` from the one `tab` is on, the nearest first,
/// once their favicons are read. With nothing to go back to, Back leads to the
/// tab that opened `tab`, so its page is the last.
pub fn pages(
    window: &BrowserWindow,
    tab: BrowserTab,
    way: Way,
    done: impl FnOnce(Vec<Page>) + 'static,
) -> Result<(), String> {
    let history = tab
        .navigation_history()
        .map_err(|error| error.to_string())?;
    let mut pages: Vec<Page> = entries(&history, way)
        .into_iter()
        .map(|entry| Page {
            entry: Some(entry.id),
            title: entry.title.clone(),
            url: entry.url.clone(),
            favicon: None,
        })
        .collect();
    if way == Way::Back
        && let Some(opener) = back::opener(window, tab)
    {
        pages.push(Page {
            entry: None,
            title: opener.title(),
            url: opener.url(),
            favicon: opener.favicon_png(),
        });
    }
    read_favicons(tab, pages, done);
    Ok(())
}

/// Goes to `entry` of `tab`'s history in `window`, or opens it in a copy of
/// the tab, with the whole history, as `open_in` says. A Mini Wren has one
/// page and no room for another, so it always goes there itself.
pub fn go_to(
    state: &State,
    window: &BrowserWindow,
    tab: BrowserTab,
    entry: NavigationEntryID,
    open_in: OpenIn,
) -> Result<(), String> {
    if open_in == OpenIn::Current || window.is_mini_wren() {
        return tab
            .go_to_navigation_entry(entry)
            .map_err(|error| error.to_string());
    }
    let browser = tab.browser().ok_or("The tab has closed.")?;
    // After the tab. Chromium takes the place after a pin's or a peek's tab,
    // which it has pinned, as the top of the list.
    let after = super::all(&browser)
        .iter()
        .position(|each| *each == tab)
        .map(|at| at + 1);
    let copy = tab
        .open_navigation_entry(entry, after, open_in == OpenIn::NewTab)
        .map_err(|error| error.to_string())?;
    // A peek is in the row of the tab behind it.
    rows::place(state, copy, Some(roles::behind(state, tab).unwrap_or(tab)));
    Ok(())
}

// The entries `way` from the current one, the nearest first.
fn entries(history: &NavigationHistory, way: Way) -> Vec<&NavigationEntry> {
    let Some(current) = history.current else {
        return Vec::new();
    };
    match way {
        Way::Back => history.entries.iter().take(current).rev().collect(),
        Way::Forward => history.entries.iter().skip(current + 1).collect(),
    }
}

// Reads the favicon of each of `pages` that is an entry of `tab`, then hands
// them to `done`, so the list shows whole and no icon comes in late.
fn read_favicons(tab: BrowserTab, pages: Vec<Page>, done: impl FnOnce(Vec<Page>) + 'static) {
    let entries: Vec<(usize, NavigationEntryID)> = pages
        .iter()
        .enumerate()
        .filter_map(|(at, page)| Some((at, page.entry?)))
        .collect();
    if entries.is_empty() {
        return done(pages);
    }
    let left = Rc::new(Cell::new(entries.len()));
    let pages = Rc::new(RefCell::new(pages));
    let done = Rc::new(Cell::new(Some(done)));
    for (at, entry) in entries {
        let (left, pages, done) = (left.clone(), pages.clone(), done.clone());
        tab.read_navigation_entry_favicon(entry, move |icon| {
            pages.borrow_mut()[at].favicon = icon.ok().map(|icon| icon.data);
            left.set(left.get() - 1);
            if left.get() == 0
                && let Some(done) = done.take()
            {
                done(pages.take());
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn history(count: u64, current: Option<usize>) -> NavigationHistory {
        let entries = (0..count)
            .map(|id| NavigationEntry {
                id,
                title: String::new(),
                url: String::new(),
            })
            .collect();
        NavigationHistory { entries, current }
    }

    fn ids(history: &NavigationHistory, way: Way) -> Vec<NavigationEntryID> {
        entries(history, way).iter().map(|entry| entry.id).collect()
    }

    #[test]
    fn each_way_lists_its_nearest_page_first_and_never_the_current_one() {
        let middle = history(5, Some(2));
        assert_eq!(ids(&middle, Way::Back), [1, 0]);
        assert_eq!(ids(&middle, Way::Forward), [3, 4]);
    }

    #[test]
    fn an_end_of_the_history_has_no_pages_past_it() {
        assert!(ids(&history(3, Some(0)), Way::Back).is_empty());
        assert!(ids(&history(3, Some(2)), Way::Forward).is_empty());
        assert!(ids(&history(0, None), Way::Back).is_empty());
        assert!(ids(&history(0, None), Way::Forward).is_empty());
    }
}
