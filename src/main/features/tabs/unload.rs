// Unloading: a tab's page is let go to free its memory, which Chromium calls
// discarding. (Its `TabState::unloaded` is wider: a restored tab that has not
// loaded yet is that too.) The tab stays where it is, and loads its page again
// once it is selected or reloaded. The user does it from a tab's menu, or Wren
// does it to tabs left unused for as long as Unload Tabs After says
// (db/settings.rs), but those it is to leave loaded (`stays_loaded`).
//
// A row goes whole: a split's two, and the peeks in front of them. Chromium
// keeps the page of a tab on show, and of each Browser's active tab.

use wren::{BrowserTab, DevTools, Error};

use super::{is_shown, roles, unused, with_peeks, with_split};
use crate::app::State;
use crate::features::analytics::{self, Event, UnloadedBy};
use crate::features::pins::keep_warm;

/// Whether unloading the row of any of `tabs` would do something.
pub fn can_unload(state: &State, tabs: &[BrowserTab]) -> bool {
    tabs.iter()
        .any(|tab| can_discard(state, &row_of(state, *tab)))
}

/// Unloads the rows of `tabs`, as the user asks, but those that can't be.
/// Nothing else keeps a page: not its sound, nor what was typed in it.
pub fn unload(state: &State, tabs: &[BrowserTab]) -> Result<(), Error> {
    let mut asked: Vec<BrowserTab> = Vec::new();
    for tab in tabs {
        let row = row_of(state, *tab);
        if !asked.contains(tab) && can_discard(state, &row) {
            asked.extend(row);
        }
    }
    let (count, failed) = discard(&asked);
    record(state, count, UnloadedBy::Menu);
    failed.map_or(Ok(()), Err)
}

/// Unloads each tab, a pin's included, that has gone unused for longer
/// than the setting says, if it is on, and the placeholders whatever it says.
/// A row stays if any of its tabs `stays_loaded`.
pub fn unload_due(state: &State) {
    unload_placeholders(state);
    let after = match state.db.settings() {
        Ok(settings) => settings.unload_after.duration(),
        Err(error) => return eprintln!("Wren unloaded no tabs: {error}"),
    };
    let Some(after) = after else {
        return;
    };
    let takes = |tab| roles::is_listed(state, tab) || roles::pin_of(state, tab).is_some();
    let mut due = Vec::new();
    for (_, rows) in unused::rows(state, after, takes) {
        for row in rows {
            let row = with_peeks(state, &row);
            if !row.iter().any(|tab| stays_loaded(state, *tab)) {
                due.extend(row);
            }
        }
    }
    let (count, failed) = discard(&due);
    if let Some(error) = failed {
        eprintln!("Wren could not unload a tab: {error:?}");
    }
    record(state, count, UnloadedBy::Unused);
}

// Whether Unload Tabs After passes over `tab`, however long it goes unused.
// Every exception to it alone is here; what also keeps a tab from being
// archived, such as its sound, is `in_use` in unused.rs. None keeps the user
// from unloading the tab.
fn stays_loaded(state: &State, tab: BrowserTab) -> bool {
    // DevTools is open on a page someone is working on.
    has_devtools(tab)
        // The user asked for it to be ready.
        || roles::pin_of(state, tab).is_some_and(|pin| keep_warm::is_on(state, pin))
}

// Unloads each Browser's placeholder but one that is the active tab. They
// are the app's, so the setting has no say in it, and they are not counted.
fn unload_placeholders(state: &State) {
    let is_active = |tab: BrowserTab| {
        tab.browser()
            .is_some_and(|browser| browser.active_tab() == Some(tab))
    };
    let mut hidden = roles::placeholders(state);
    hidden.retain(|tab| !is_active(*tab));
    if let (_, Some(error)) = discard(&hidden) {
        eprintln!("Wren could not unload a placeholder: {error:?}");
    }
}

fn row_of(state: &State, tab: BrowserTab) -> Vec<BrowserTab> {
    with_peeks(state, &with_split(tab))
}

fn can_discard(state: &State, row: &[BrowserTab]) -> bool {
    row.iter().any(|tab| is_awake(*tab)) && !row.iter().any(|tab| is_shown(state, *tab))
}

// Whether the tab has a page to let go. One that has gone has none.
fn is_awake(tab: BrowserTab) -> bool {
    tab.state().is_ok_and(|state| !state.discarded)
}

fn has_devtools(tab: BrowserTab) -> bool {
    tab.state()
        .is_ok_and(|state| state.devtools != DevTools::Closed)
}

// Lets go of the pages of those of `tabs` that have one: how many it did, and
// the last failure, which does not stop the rest.
fn discard(tabs: &[BrowserTab]) -> (usize, Option<Error>) {
    let mut count = 0;
    let mut failed = None;
    for tab in tabs.iter().filter(|tab| is_awake(**tab)) {
        match tab.discard() {
            Ok(()) => count += 1,
            Err(error) => failed = Some(error),
        }
    }
    (count, failed)
}

fn record(state: &State, count: usize, by: UnloadedBy) {
    if count > 0 {
        analytics::record(state, Event::TabsUnloaded { count, by });
    }
}
