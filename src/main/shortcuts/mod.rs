// The keys Wren runs: the commands Settings' Shortcuts pane lists
// (commands.rs), each with the key the user gave it or its default and who
// gets that key when a site uses it too (rows.rs), and the keys Wren keeps
// for itself (keys.rs). They go into Wren Runtime's shortcut list with each
// main menu (list.rs).

mod commands;
mod keys;
mod list;
mod rows;

use std::cell::RefCell;

use wren::{BrowserType, MainThread, MenuItem, ShortcutEvent, ShortcutMoment};

pub use keys::modifiers;
pub use rows::Row;

use crate::app::State;
use crate::db::{Keys, ShortcutChanges, SpaceId};

/// What the part keeps between calls.
#[derive(Default)]
pub struct Shortcuts {
    /// The places in the list set last of the entries that run in a tab's
    /// page alone (list.rs).
    tab_only: RefCell<Vec<usize>>,
}

/// Every command as it is now, in the pane's order.
pub fn rows(state: &State) -> Vec<Row> {
    rows::resolve(&changes(state))
}

/// The key command `id` has now, if it has one.
pub fn keys_of(state: &State, id: &str) -> Option<Keys> {
    rows(state)
        .into_iter()
        .find(|row| row.command.id == id)
        .and_then(|row| row.keys)
}

/// Sets Wren Runtime's list for `menu`, the main menu just set, whose
/// Spaces menu lists `spaces`. If Wren Runtime refuses it, every command
/// has its default key, so none is lost.
pub fn set_list(state: &State, mt: MainThread, menu: &[MenuItem], spaces: &[(SpaceId, String)]) {
    let list = list::build(&rows(state), menu, spaces, mt.default_shortcuts());
    let list = match mt.set_shortcuts(&list.entries) {
        Ok(()) => list,
        Err(error) => {
            eprintln!("Wren took no shortcuts, and sets the default ones: {error:?}");
            let list = list::build(&rows::defaults(), menu, spaces, mt.default_shortcuts());
            if let Err(error) = mt.set_shortcuts(&list.entries) {
                eprintln!("Wren took no default shortcuts: {error:?}");
            }
            list
        }
    };
    state.shortcuts.tab_only.replace(list.tab_only);
}

/// Whether the key of `event`, an entry of the list's, goes on as if it had
/// none: to the page, or past it.
/// - An entry for a tab's page alone, as Escape's are, goes on anywhere
///   else, such as in Wren's own pages.
/// - A key before the page waits for the page while a tab's page is in full
///   screen, or in an app's window, as Chrome lets a game have ⌘W there. The
///   page has it first, and the command's entry after the page runs if the
///   page leaves it.
pub fn passes_on(state: &State, event: &ShortcutEvent) -> bool {
    if event.tab.is_none() && state.shortcuts.tab_only.borrow().contains(&event.index) {
        return true;
    }
    event.moment == ShortcutMoment::BeforePage
        && event.browser.as_ref().is_some_and(|browser| {
            browser.fullscreen_tab().is_some()
                || matches!(
                    browser.browser_type(),
                    BrowserType::App | BrowserType::AppPopup
                )
        })
}

// What the user changed of the commands, or nothing if it can't be read.
fn changes(state: &State) -> ShortcutChanges {
    state.db.shortcut_changes().unwrap_or_else(|error| {
        eprintln!("Wren could not read the shortcuts: {error}");
        ShortcutChanges::new()
    })
}
