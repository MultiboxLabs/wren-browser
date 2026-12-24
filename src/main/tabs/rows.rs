// Which row a tab is in. A window laid out as a stack (Layout Mode) shows its
// tabs in rows, each row's side by side, in the Browser's own order: that of the
// rows is that of their first tabs. No other layout reads it.
//
// A row is named by the persistent ID of the tab that started it, and a tab that
// joined no other's is in its own. So only those that joined one are kept, across
// launches too (db/rows.rs), and a row outlives the tab that started it.
//
// A tab joins the row of the one it is opened beside (`place`), or of the one
// whose page opened it (`follow`).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use wren::{Browser, BrowserTab, TabSplit};

use crate::app::State;
use crate::clipboard;
use crate::db::{Db, LayoutMode};

/// The rows tabs joined, and the tabs whose row is settled.
#[derive(Default)]
pub(crate) struct Rows {
    // By the tab's persistent ID.
    joined: RefCell<HashMap<String, String>>,
    // Those that have come, so that each is judged by what opened it once.
    settled: RefCell<HashSet<BrowserTab>>,
}

impl Rows {
    pub fn new(db: &Db) -> Rows {
        let joined = db.tab_rows().unwrap_or_else(|error| {
            eprintln!("Wren could not read the tabs' rows: {error}");
            HashMap::new()
        });
        Rows {
            joined: RefCell::new(joined),
            settled: RefCell::default(),
        }
    }
}

/// The row of the tab with this persistent ID, in `split` if it is in one: a
/// split's two are in its first's.
pub fn of(state: &State, persistent_id: &str, split: Option<TabSplit>) -> String {
    let first = split
        .and_then(|split| super::in_split(split).ok())
        .and_then(|both| both.first().map(|tab| tab.persistent_id()));
    let id = first.as_deref().unwrap_or(persistent_id);
    let joined = state.tabs.rows.joined.borrow();
    joined.get(id).map_or(id, String::as_str).to_owned()
}

/// Puts `tab`, which the user has just opened, in the row of `beside`, or in one
/// of its own for none, whatever opened it.
pub fn place(state: &State, tab: BrowserTab, beside: Option<BrowserTab>) {
    state.tabs.rows.settled.borrow_mut().insert(tab);
    let Some(beside) = beside else {
        return;
    };
    let id = tab.persistent_id();
    let row = of(state, &beside.persistent_id(), super::split_of(beside));
    // One of a window off the record leaves nothing on disk.
    let kept = tab
        .browser()
        .is_some_and(|browser| !clipboard::is_off_the_record(&browser));
    if kept && let Err(error) = state.db.set_tab_row(&id, &row) {
        eprintln!("Wren could not keep a tab's row: {error}");
    }
    state.tabs.rows.joined.borrow_mut().insert(id, row);
}

/// Puts each tab that has come to `browser`, opened by the page of another there,
/// in that one's row, while the windows are laid out as a stack.
pub fn follow(state: &State, browser: &Browser) {
    let stacked = state.db.layout_mode() == LayoutMode::Stack;
    let new: Vec<BrowserTab> = {
        let mut settled = state.tabs.rows.settled.borrow_mut();
        settled.retain(|tab| tab.browser().is_some());
        super::all(browser)
            .into_iter()
            .filter(|tab| settled.insert(*tab))
            .collect()
    };
    if !stacked {
        return;
    }
    for tab in new {
        let opener = tab
            .state()
            .ok()
            .and_then(|state| state.opened_by)
            .filter(|opener| opener.browser().as_ref() == Some(browser));
        place(state, tab, opener);
    }
}
