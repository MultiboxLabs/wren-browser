// Which row a tab is in. A window laid out as a stack (Layout Mode) shows its
// tabs in rows, each row's side by side, in the Browser's own order: that of the
// rows is that of their first tabs. No other layout reads it.
//
// A row is named by the persistent ID of the tab that started it, and a tab that
// joined no other's is in its own. So only those that joined one, or were
// resized, are kept, across launches too (db/rows.rs), and a row outlives the tab
// that started it.
//
// A tab joins the row of the one it is opened beside (`place`), or of the one
// whose page opened it (`follow`). How wide its page is there is kept with its
// row, once the user resizes it (`set_width`). Until then the page decides, by
// how many the row has.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use wren::{Browser, BrowserTab, TabSplit};

use crate::app::State;
use crate::clipboard;
use crate::db::{Db, LayoutMode, TabRow};

/// A page's narrowest and widest, as shares of its row's room.
const WIDTHS: (f64, f64) = (0.25, 1.0);

/// The tabs' rows and widths that are kept, and the tabs whose row is settled.
#[derive(Default)]
pub(crate) struct Rows {
    // By the tab's persistent ID.
    kept: RefCell<HashMap<String, TabRow>>,
    // Those that have come, so that each is judged by what opened it once.
    settled: RefCell<HashSet<BrowserTab>>,
}

impl Rows {
    pub fn new(db: &Db) -> Rows {
        let kept = db.tab_rows().unwrap_or_else(|error| {
            eprintln!("Wren could not read the tabs' rows: {error}");
            HashMap::new()
        });
        Rows {
            kept: RefCell::new(kept),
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
    let kept = state.tabs.rows.kept.borrow();
    kept.get(id).map_or(id, |kept| &kept.row).to_owned()
}

/// The width the user gave the page of the tab with this persistent ID, if any.
pub fn width_of(state: &State, persistent_id: &str) -> Option<f64> {
    state.tabs.rows.kept.borrow().get(persistent_id)?.width
}

/// Gives `tab`'s page `width`, a share of its row's room.
pub fn set_width(state: &State, tab: BrowserTab, width: f64) {
    let id = tab.persistent_id();
    let row = match state.tabs.rows.kept.borrow().get(&id) {
        Some(kept) => kept.row.clone(),
        None => id.clone(),
    };
    let (narrowest, widest) = WIDTHS;
    let width = Some(width.clamp(narrowest, widest));
    keep(state, tab, id, TabRow { row, width });
}

/// Puts `tab`, which the user has just opened, in the row of `beside`, or in one
/// of its own for none, whatever opened it.
pub fn place(state: &State, tab: BrowserTab, beside: Option<BrowserTab>) {
    state.tabs.rows.settled.borrow_mut().insert(tab);
    let Some(beside) = beside else {
        return;
    };
    let row = of(state, &beside.persistent_id(), super::split_of(beside));
    keep(state, tab, tab.persistent_id(), TabRow { row, width: None });
}

// Keeps the row and the width of `tab`, whose persistent ID is `id`. One of a
// window off the record leaves nothing on disk.
fn keep(state: &State, tab: BrowserTab, id: String, kept: TabRow) {
    let on_disk = tab
        .browser()
        .is_some_and(|browser| !clipboard::is_off_the_record(&browser));
    if on_disk && let Err(error) = state.db.set_tab_row(&id, &kept) {
        eprintln!("Wren could not keep a tab's row: {error}");
    }
    state.tabs.rows.kept.borrow_mut().insert(id, kept);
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
