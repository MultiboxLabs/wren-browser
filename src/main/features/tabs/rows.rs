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
//
// The user moves a tab along its row, to another or to one of its own (`move_to`),
// which moves it in the Browser too, as that has the order. Its split goes with
// it. A pin's tab stays, as Chromium keeps those before the list's: taken to a
// row further down, it would take that row up with it.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use wren::{Browser, BrowserTab, MainThread, TabSplit};

use super::roles::{self, Role};
use crate::app::State;
use crate::db::{Db, TabRow};
use crate::features::clipboard;
use crate::features::windows;
use crate::ipc;

/// A page's narrowest and widest, as shares of its row's room.
const WIDTHS: (f64, f64) = (0.25, 1.0);

/// The tabs' rows and widths that are kept, and the tabs whose row is settled.
#[derive(Default)]
pub(crate) struct Rows {
    // Persistent rows for regular (non-off-the-record) tabs, by persistent ID.
    kept: RefCell<HashMap<String, TabRow>>,
    // In-memory rows for off-the-record tabs, pruned as soon as they close so
    // private tabs never leak into `kept` or SQLite.
    ephemeral: RefCell<HashMap<String, (BrowserTab, TabRow)>>,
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
            ephemeral: RefCell::default(),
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
    if let Some(kept) = state.tabs.rows.kept.borrow().get(id) {
        return kept.row.clone();
    }
    if let Some((_, kept)) = state.tabs.rows.ephemeral.borrow().get(id) {
        return kept.row.clone();
    }
    id.to_owned()
}

/// The width the user gave the page of the tab with this persistent ID, if any.
pub fn width_of(state: &State, persistent_id: &str) -> Option<f64> {
    state
        .tabs
        .rows
        .kept
        .borrow()
        .get(persistent_id)
        .and_then(|kept| kept.width)
        .or_else(|| {
            state
                .tabs
                .rows
                .ephemeral
                .borrow()
                .get(persistent_id)
                .and_then(|(_, kept)| kept.width)
        })
}

/// Gives the page of `tab`, one of `browser`'s, `width`, a share of its row's
/// room, and tells the page.
pub fn set_width(state: &State, browser: &Browser, tab: BrowserTab, width: f64) {
    let id = tab.persistent_id();
    let row = of(state, &id, None);
    let (narrowest, widest) = WIDTHS;
    let width = Some(width.clamp(narrowest, widest));
    keep(state, tab, id, TabRow { row, width });
    if let Some(window) = state.windows.of(browser) {
        let mut changes = ipc::TabChanges::default();
        changes.hear_tab(tab);
        changes.send(state, &window, browser);
    }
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

/// Forgets closed tabs from `settled` and ephemeral off-the-record rows.
pub fn forget_closed(state: &State) {
    let settled: Vec<BrowserTab> = state.tabs.rows.settled.borrow().iter().copied().collect();
    let closed_settled: Vec<BrowserTab> = settled
        .into_iter()
        .filter(|tab| tab.browser().is_none())
        .collect();
    if !closed_settled.is_empty() {
        let mut map = state.tabs.rows.settled.borrow_mut();
        for tab in closed_settled {
            map.remove(&tab);
        }
    }
    let ephemeral: Vec<(String, BrowserTab)> = state
        .tabs
        .rows
        .ephemeral
        .borrow()
        .iter()
        .map(|(id, (tab, _))| (id.clone(), *tab))
        .collect();
    let closed_ephemeral: Vec<String> = ephemeral
        .into_iter()
        .filter(|(_, tab)| tab.browser().is_none())
        .map(|(id, _)| id)
        .collect();
    if !closed_ephemeral.is_empty() {
        let mut map = state.tabs.rows.ephemeral.borrow_mut();
        for id in closed_ephemeral {
            map.remove(&id);
        }
    }
}

// Single write path for persisting a tab's row to SQLite.
fn persist_row(state: &State, id: &str, kept: &TabRow) {
    if let Err(error) = state.db.set_tab_row(id, kept) {
        eprintln!("Wren could not keep a tab's row: {error}");
    }
}

// Keeps the row and the width of `tab`, whose persistent ID is `id`. One of a
// window off the record stays out of `kept` and off disk.
fn keep(state: &State, tab: BrowserTab, id: String, kept: TabRow) {
    let Some(browser) = tab.browser() else {
        return;
    };
    if clipboard::is_off_the_record(&browser) {
        state
            .tabs
            .rows
            .ephemeral
            .borrow_mut()
            .insert(id, (tab, kept));
        return;
    }
    persist_row(state, &id, &kept);
    state.tabs.rows.kept.borrow_mut().insert(id, kept);
}

/// Puts each tab that has come to `browser`, opened by the page of another there,
/// in that one's row, while the windows are laid out as a stack.
pub fn follow(state: &State, browser: &Browser) {
    forget_closed(state);
    let all = super::all(browser);
    let new: Vec<BrowserTab> = {
        let mut settled = state.tabs.rows.settled.borrow_mut();
        all.into_iter().filter(|tab| settled.insert(*tab)).collect()
    };
    if !windows::layout(state).rows {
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

/// Where a tab is moved to, by another of the Browser's, which stands for its
/// split if it is in one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RowPlace<T = BrowserTab> {
    /// In the row of `tab`, right before it, or `after` it.
    Beside { tab: T, after: bool },
    /// In a row of its own, right above that of `tab`, or below it (`after`).
    Alone { tab: T, after: bool },
}

/// Which way a key moves a tab.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Toward {
    Left,
    Right,
    Above,
    Below,
}

/// Moves `tab` one place along its row, or to the row above or below, at the
/// same place along it. Past the first or last row, it gets one of its own there,
/// unless it is in one already. A peek stands for the tab behind it.
pub fn move_by(
    state: &State,
    mt: MainThread,
    browser: &Browser,
    tab: BrowserTab,
    toward: Toward,
) -> Result<(), String> {
    let tab = match roles::of(state, tab) {
        Role::Peek { behind, .. } => behind,
        _ => tab,
    };
    let tab = first_of(tab);
    match place_toward(&drawn(state, browser), tab, toward) {
        Some(place) => move_to(state, mt, browser, tab, place),
        None => Ok(()),
    }
}

/// Moves `tab` to `place`, and tells the page.
pub fn move_to(
    state: &State,
    mt: MainThread,
    browser: &Browser,
    tab: BrowserTab,
    place: RowPlace,
) -> Result<(), String> {
    let moving = super::with_split(tab);
    let (RowPlace::Beside { tab: by, .. } | RowPlace::Alone { tab: by, .. }) = place;
    let by = first_of(by);
    if moving.contains(&by) {
        return Ok(());
    }
    if !moving.iter().all(|tab| roles::is_listed(state, *tab)) {
        return Err("A pin's tab stays in its row.".into());
    }
    let on_disk = !clipboard::is_off_the_record(browser);
    let ids: Vec<String> = moving.iter().map(|tab| tab.persistent_id()).collect();
    let (place, row) = match place {
        RowPlace::Beside { after, .. } => (
            RowPlace::Beside { tab: by, after },
            of(state, &by.persistent_id(), super::split_of(by)),
        ),
        RowPlace::Alone { after, .. } => {
            let name = if on_disk {
                free_name_in(&state.tabs.rows.kept.borrow(), &ids)
            } else {
                let ephemeral = state.tabs.rows.ephemeral.borrow();
                free_name(
                    ephemeral
                        .iter()
                        .map(|(tab, (_, kept))| (tab.as_str(), kept.row.as_str())),
                    &ids,
                )
            };
            (RowPlace::Alone { tab: by, after }, name)
        }
    };
    let mut rows = drawn(state, browser);
    for row in &mut rows {
        row.retain(|tab| !moving.contains(tab));
    }
    rows.retain(|row| !row.is_empty());
    let mut rest = super::listed(state, browser);
    rest.retain(|tab| !moving.contains(tab));
    let to = index_at(&rows, &rest, place);

    // Between two tabs of a group it is in that group, as Chromium has it, and
    // at the edge of its own it stays in that.
    let group_at = |at: usize| rest.get(at)?.state().ok()?.group;
    let sides = [to.checked_sub(1).and_then(group_at), group_at(to)];
    let own = moving.first().and_then(|tab| tab.state().ok()?.group);
    let group = match sides {
        [before, after] if before == after => before,
        _ => own.filter(|_| sides.contains(&own)),
    };

    // Update in-memory rows before the Chromium move so listeners fired during
    // the move see the new row; persist to SQLite only once Chromium confirms
    // the move, and roll back in-memory state if the move fails.
    let updates: Vec<(BrowserTab, String, TabRow)> = moving
        .iter()
        .zip(ids)
        .map(|(&tab, id)| {
            let width = width_of(state, &id);
            (
                tab,
                id,
                TabRow {
                    row: row.clone(),
                    width,
                },
            )
        })
        .collect();
    enum Previous {
        Kept(Vec<(String, Option<TabRow>)>),
        Ephemeral(Vec<(String, Option<(BrowserTab, TabRow)>)>),
    }
    let previous = if on_disk {
        let mut kept = state.tabs.rows.kept.borrow_mut();
        Previous::Kept(apply_entries(
            &mut kept,
            updates
                .iter()
                .map(|(_, id, next)| (id.clone(), next.clone())),
        ))
    } else {
        let mut ephemeral = state.tabs.rows.ephemeral.borrow_mut();
        Previous::Ephemeral(apply_entries(
            &mut ephemeral,
            updates
                .iter()
                .map(|(tab, id, next)| (id.clone(), (*tab, next.clone()))),
        ))
    };

    let moved = match super::split_of(tab) {
        Some(split) => super::move_split(state, mt, browser, split, to, group),
        None => super::move_tab(state, mt, browser, tab, to, group),
    };
    match moved {
        Ok(()) => {
            if on_disk {
                for (_, id, next) in &updates {
                    persist_row(state, id, next);
                }
            }
            if let Some(window) = state.windows.of(browser) {
                ipc::send_tabs(state, &window, browser);
            }
            Ok(())
        }
        Err(error) => {
            match previous {
                Previous::Kept(entries) => {
                    rollback_entries(&mut state.tabs.rows.kept.borrow_mut(), entries);
                }
                Previous::Ephemeral(entries) => {
                    rollback_entries(&mut state.tabs.rows.ephemeral.borrow_mut(), entries);
                }
            }
            if let Some(window) = state.windows.of(browser) {
                ipc::send_tabs(state, &window, browser);
            }
            Err(error.to_string())
        }
    }
}

// The first tab of `tab`'s split, by which the rows here have it, or itself.
fn first_of(tab: BrowserTab) -> BrowserTab {
    super::with_split(tab).first().copied().unwrap_or(tab)
}

// The rows as the page draws them (src/renderer/stores/rows.ts), a split's two by
// its first.
fn drawn(state: &State, browser: &Browser) -> Vec<Vec<BrowserTab>> {
    let mut rows: Vec<(String, Vec<BrowserTab>)> = Vec::new();
    for tab in super::all(browser) {
        let in_row = matches!(roles::of(state, tab), Role::Listed | Role::Pin(_));
        if !in_row || first_of(tab) != tab {
            continue;
        }
        let name = of(state, &tab.persistent_id(), super::split_of(tab));
        match rows.iter_mut().find(|(row, _)| *row == name) {
            Some((_, tabs)) => tabs.push(tab),
            None => rows.push((name, vec![tab])),
        }
    }
    rows.into_iter().map(|(_, tabs)| tabs).collect()
}

// Where `tab` goes from its place in `rows`; none if it stays.
fn place_toward<T: Copy + PartialEq>(
    rows: &[Vec<T>],
    tab: T,
    toward: Toward,
) -> Option<RowPlace<T>> {
    let (row, at) = rows.iter().enumerate().find_map(|(row, tabs)| {
        let at = tabs.iter().position(|each| *each == tab)?;
        Some((row, at))
    })?;
    let after = matches!(toward, Toward::Right | Toward::Below);
    let step = |from: usize| {
        if after {
            Some(from + 1)
        } else {
            from.checked_sub(1)
        }
    };
    if matches!(toward, Toward::Left | Toward::Right) {
        let beside = step(at).and_then(|to| rows[row].get(to))?;
        return Some(RowPlace::Beside {
            tab: *beside,
            after,
        });
    }
    if let Some(tabs) = step(row).and_then(|to| rows.get(to)) {
        return Some(match tabs.get(at) {
            Some(there) => RowPlace::Beside {
                tab: *there,
                after: false,
            },
            None => RowPlace::Beside {
                tab: *tabs.last()?,
                after: true,
            },
        });
    }
    let left = rows[row].iter().find(|each| **each != tab)?;
    Some(RowPlace::Alone { tab: *left, after })
}

// The index of `place` in `rest`, the listed tabs but for those moving, whose
// `rows` have a split's two by its first. A pin's tab is in a row and not in the
// list, and its row before any other.
fn index_at<T: Copy + PartialEq>(rows: &[Vec<T>], rest: &[T], place: RowPlace<T>) -> usize {
    let index_of = |tab: &T| rest.iter().position(|each| each == tab);
    let row_of = |tab: &T| rows.iter().position(|row| row.contains(tab));
    match place {
        RowPlace::Beside { tab, after } => {
            let Some(at) = index_of(&tab) else {
                // After a pin's: before the first of its row that the list has.
                let row = row_of(&tab).map_or(&[][..], |row| &rows[row]);
                return row.iter().find_map(index_of).unwrap_or(0);
            };
            if !after {
                return at;
            }
            // Past the second of its split too, which no row has by itself.
            let next = rest[at + 1..].iter().position(|tab| row_of(tab).is_some());
            next.map_or(rest.len(), |next| at + 1 + next)
        }
        RowPlace::Alone { tab, after } => {
            let row = row_of(&tab).map(|row| row + usize::from(after));
            match row
                .and_then(|row| rows.get(row))
                .and_then(|row| row.first())
            {
                Some(first) => index_of(first).unwrap_or(0),
                None => rest.len(),
            }
        }
    }
}

// Inserts `updates` into `map`, returning each key's previous value for rollback.
fn apply_entries<V>(
    map: &mut HashMap<String, V>,
    updates: impl IntoIterator<Item = (String, V)>,
) -> Vec<(String, Option<V>)> {
    updates
        .into_iter()
        .map(|(id, next)| {
            let old = map.insert(id.clone(), next);
            (id, old)
        })
        .collect()
}

// Restores `previous` values into `map` after a failed move.
fn rollback_entries<V>(map: &mut HashMap<String, V>, previous: Vec<(String, Option<V>)>) {
    for (id, old) in previous {
        match old {
            Some(old) => {
                map.insert(id, old);
            }
            None => {
                map.remove(&id);
            }
        }
    }
}

fn free_name_in(kept: &HashMap<String, TabRow>, moving: &[String]) -> String {
    free_name(
        kept.iter()
            .map(|(tab, kept)| (tab.as_str(), kept.row.as_str())),
        moving,
    )
}

// A name for a row of the tabs with these IDs alone: the first's, or while others
// are still in the row it started, one of its own after that.
fn free_name<'a>(existing: impl Iterator<Item = (&'a str, &'a str)>, moving: &[String]) -> String {
    let taken: HashSet<&str> = existing
        .filter(|(tab, _)| !moving.iter().any(|each| each == tab))
        .map(|(_, row)| row)
        .collect();
    let first = moving.first().cloned().unwrap_or_default();
    let mut name = first.clone();
    let mut number = 2;
    while taken.contains(name.as_str()) {
        name = format!("{first}/{number}");
        number += 1;
    }
    name
}

#[cfg(test)]
mod tests {
    use super::RowPlace::{Alone, Beside};
    use super::*;

    fn rows() -> Vec<Vec<char>> {
        vec![vec!['a', 'b', 'c'], vec!['d'], vec!['e', 'f']]
    }

    #[test]
    fn a_key_moves_a_tab_along_its_row_and_stops_at_the_ends() {
        let toward = |tab, toward| place_toward(&rows(), tab, toward);
        let (tab, after) = ('c', true);
        assert_eq!(toward('b', Toward::Right), Some(Beside { tab, after }));
        let (tab, after) = ('a', false);
        assert_eq!(toward('b', Toward::Left), Some(Beside { tab, after }));
        assert_eq!(toward('a', Toward::Left), None);
        assert_eq!(toward('c', Toward::Right), None);
    }

    #[test]
    fn a_key_moves_a_tab_to_the_next_row_at_the_same_place() {
        let toward = |tab, toward| place_toward(&rows(), tab, toward);
        let (tab, after) = ('e', false);
        assert_eq!(toward('d', Toward::Below), Some(Beside { tab, after }));
        // Past the end of a shorter row, after its last.
        let (tab, after) = ('d', true);
        assert_eq!(toward('c', Toward::Below), Some(Beside { tab, after }));
    }

    #[test]
    fn past_the_last_row_a_tab_gets_its_own_unless_it_has_one() {
        let (tab, after) = ('f', true);
        let below = place_toward(&rows(), 'e', Toward::Below);
        assert_eq!(below, Some(Alone { tab, after }));
        let (tab, after) = ('b', false);
        let above = place_toward(&rows(), 'a', Toward::Above);
        assert_eq!(above, Some(Alone { tab, after }));
        assert_eq!(place_toward(&[vec!['a']], 'a', Toward::Above), None);
    }

    #[test]
    fn a_place_is_an_index_among_the_tabs_that_stay() {
        // 'p' is a pin's tab, in a row and not in the list, and 'B' the second of
        // the split 'b' stands for.
        let rows = vec![vec!['p', 'a'], vec!['b', 'c'], vec!['d']];
        let rest = ['a', 'b', 'B', 'c', 'd'];
        let index = |place| index_at(&rows, &rest, place);
        let beside = |tab, after| index(Beside { tab, after });
        let alone = |tab, after| index(Alone { tab, after });
        assert_eq!(beside('b', false), 1);
        assert_eq!(beside('b', true), 3);
        assert_eq!(beside('d', true), 5);
        assert_eq!(beside('p', true), 0);
        assert_eq!(alone('p', true), 1);
        assert_eq!(alone('d', false), 4);
        assert_eq!(alone('d', true), 5);
    }

    #[test]
    fn a_tab_that_leaves_the_row_it_started_leaves_its_name_too() {
        let in_row = |row: &str| TabRow {
            row: row.into(),
            width: None,
        };
        let mut kept = HashMap::from([("b".to_string(), in_row("a"))]);
        assert_eq!(free_name_in(&kept, &["c".into()]), "c");
        assert_eq!(free_name_in(&kept, &["a".into()]), "a/2");
        kept.insert("c".into(), in_row("a/2"));
        assert_eq!(free_name_in(&kept, &["a".into()]), "a/3");
        assert_eq!(free_name_in(&kept, &["a".into(), "b".into()]), "a");
    }

    #[test]
    fn failed_move_rolls_back_both_new_and_updated_entries() {
        let row = |name: &str, width| TabRow {
            row: name.into(),
            width,
        };
        let mut kept = HashMap::from([("existing".to_string(), row("r1", Some(0.4)))]);
        let previous = apply_entries(
            &mut kept,
            [
                ("existing".to_string(), row("r2", Some(0.4))),
                ("new".to_string(), row("r2", None)),
            ],
        );
        assert_eq!(kept.get("existing").unwrap().row, "r2");
        assert_eq!(kept.get("new").unwrap().row, "r2");

        rollback_entries(&mut kept, previous);
        assert_eq!(kept.get("existing").unwrap().row, "r1");
        assert_eq!(kept.get("existing").unwrap().width, Some(0.4));
        assert!(!kept.contains_key("new"));
    }
}
