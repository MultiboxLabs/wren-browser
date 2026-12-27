// The sidebar's list of tabs: every index the list, its moves and its menu
// use counts only listed tabs (`listed`) and converts to Chromium's Browser
// index solely through `at_list`. A pin's tab, a peek, a leaving tab and the
// placeholder are not in the list.
//
// Tabs brought from another Browser move directly if it is of their profile,
// or close and recreate if it is of another (recreate.rs).

use std::rc::Rc;

use wren::{Browser, BrowserTab, BrowserType, Error, MainThread, TabGroup, TabSplit};

use super::{all, in_group, in_split, placeholder, recreate, roles};
use crate::app::State;
use crate::features::pins;
use crate::features::windows::Place;

/// The tabs the sidebar's list shows, in its order: those whose role is to
/// be listed (roles.rs), which a pin's tab and the placeholder are not.
pub fn listed(state: &State, browser: &Browser) -> Vec<BrowserTab> {
    all(browser)
        .into_iter()
        .filter(|tab| roles::is_listed(state, *tab))
        .collect()
}

/// Converts `index` among the listed tabs into Chromium's Browser index:
/// where the listed tab at `index` sits now, or past the last listed tab.
/// With none listed, lands right after Chromium's pinned prefix.
pub(super) fn at_list(state: &State, browser: &Browser, index: usize) -> usize {
    let tabs = all(browser);
    let listed: Vec<bool> = tabs
        .iter()
        .map(|tab| roles::is_listed(state, *tab))
        .collect();
    let pinned_prefix = || {
        tabs.iter()
            .take_while(|tab| tab.state().is_ok_and(|state| state.pinned))
            .count()
    };
    list_index_at(&listed, pinned_prefix, index)
}

fn list_index_at(listed: &[bool], pinned_prefix: impl FnOnce() -> usize, index: usize) -> usize {
    let mut places = listed
        .iter()
        .enumerate()
        .filter_map(|(at, is_listed)| is_listed.then_some(at));
    if let Some(at) = places.nth(index) {
        return at;
    }
    listed
        .iter()
        .rposition(|is_listed| *is_listed)
        .map_or_else(pinned_prefix, |last| last + 1)
}

// What keeps tabs together in the sidebar's list: a group's, or a split's.
#[derive(Clone, Copy, PartialEq)]
enum Together {
    Group(TabGroup),
    Split(TabSplit),
}

// The runs of tabs a tab moves among, as the sidebar draws them, and which
// is the tab's: the tabs of a group together, then a split's two together,
// and each other tab alone. A tab in a group moves among that group's.
fn runs(
    state: &State,
    browser: &Browser,
    tab: BrowserTab,
) -> Result<(Vec<Vec<BrowserTab>>, usize), Error> {
    let group = tab.state()?.group;
    let among = match group {
        Some(group) => in_group(browser, group),
        None => listed(state, browser),
    };
    let mut runs: Vec<Vec<BrowserTab>> = Vec::new();
    let mut last = None;
    for each in among {
        let state = each.state()?;
        // Within a group, its tabs are not together as a group's.
        let together = match (group, state.group, state.split) {
            (None, Some(group), _) => Some(Together::Group(group)),
            (_, _, Some(split)) => Some(Together::Split(split)),
            _ => None,
        };
        match runs.last_mut() {
            Some(run) if together.is_some() && together == last => run.push(each),
            _ => runs.push(vec![each]),
        }
        last = together;
    }
    let mine = runs.iter().position(|run| run.contains(&tab)).unwrap_or(0);
    Ok((runs, mine))
}

/// Moves `tab`, of the Browser for `place`, one place up (`by` -1) or down
/// (1), as Move Tab Up and Move Tab Down do: a peek stands for the tab behind
/// it, a pin's moves its pin among the pins beside it (`pins::move_by`), and
/// any other listed tab moves in the list.
pub fn move_by(
    state: &State,
    mt: MainThread,
    place: &Place,
    browser: &Browser,
    tab: BrowserTab,
    by: isize,
) -> Result<(), String> {
    let tab = roles::behind(state, tab).unwrap_or(tab);
    match roles::of(state, tab) {
        roles::Role::Pin(claim) => pins::move_by(state, place, claim.pin, by),
        roles::Role::Listed => {
            move_in_list(state, mt, browser, tab, by).map_err(|error| error.to_string())
        }
        roles::Role::Placeholder | roles::Role::Leaving | roles::Role::Peek { .. } => Ok(()),
    }
}

// Moves a tab one place up the list (`by` -1) or down (1), past a tab, a
// split or a whole group, as dragging it there would. Its split goes with it.
fn move_in_list(
    state: &State,
    mt: MainThread,
    browser: &Browser,
    tab: BrowserTab,
    by: isize,
) -> Result<(), Error> {
    let (runs, mine) = runs(state, browser, tab)?;
    let all = listed(state, browser);
    let spans: Vec<(usize, usize)> = runs
        .iter()
        .map(|run| {
            let start = all.iter().position(|each| *each == run[0]).unwrap_or(0);
            (start, run.len())
        })
        .collect();
    let Some(to) = run_move_target(&spans, mine, by) else {
        return Ok(());
    };
    let tab_state = tab.state()?;
    match tab_state.split {
        Some(split) => move_split(state, mt, browser, split, to, tab_state.group),
        None => move_tab(state, mt, browser, tab, to, tab_state.group),
    }
}

// Destination listed index for moving run `mine` by `by` among `(start, len)` runs.
fn run_move_target(runs: &[(usize, usize)], mine: usize, by: isize) -> Option<usize> {
    let next = mine
        .checked_add_signed(by)
        .filter(|next| *next < runs.len())?;
    let (next_start, next_len) = runs[next];
    let (_, mine_len) = runs[mine];
    // Down, it lands past the run, which the tabs of its own then leave.
    Some(if by < 0 {
        next_start
    } else {
        next_start + next_len - mine_len
    })
}

/// Moves a tab to `to` among the listed tabs, into `group` (None: out of
/// any). Joining a group puts the tab at the group's nearer end and leaving
/// puts it out past that end, and the move then keeps the group, as the tab
/// lands next to one of its tabs, or, leaving, next to none.
pub fn move_tab(
    state: &State,
    mt: MainThread,
    browser: &Browser,
    tab: BrowserTab,
    to: usize,
    group: Option<TabGroup>,
) -> Result<(), Error> {
    if tab.state()?.group != group {
        match group {
            Some(group) => group.add(&[tab])?,
            None => BrowserTab::ungroup(mt, &[tab])?,
        }
    }
    move_alone(state, browser, tab, to)
}

/// Brings `moving`, tabs of one other Browser, to `to` among `browser`'s
/// listed tabs, the first of them shown there, then calls `done` with them
/// as they are in `browser`, in the order of `moving`. They move at once if
/// `browser` is of their profile: a normal Browser's keep their IDs
/// (`move_in`), and a popup's tab becomes a new one, its page not loaded
/// again, as its popup closes. If `browser` is of another profile, they
/// close and are made again there once they have gone
/// (`recreate::recreate_in`), and a page that keeps its tab keeps them all
/// where they are, with `Error::Cancelled`.
pub fn bring_in(
    state: &Rc<State>,
    mt: MainThread,
    browser: &Browser,
    moving: &[BrowserTab],
    to: usize,
    done: impl FnOnce(Result<Vec<BrowserTab>, Error>) + 'static,
) {
    let Some(from) = moving.first().and_then(|tab| tab.browser()) else {
        return done(Err(Error::TabUnavailable));
    };
    if crosses_profile(&from, browser) {
        return recreate::recreate_in(state, mt, browser, moving, to, done);
    }
    done(match from.browser_type() {
        BrowserType::Normal => move_in(state, browser, moving, to).map(|()| moving.to_vec()),
        BrowserType::Popup | BrowserType::AppPopup => moving
            .iter()
            .map(|tab| browser.move_popup_tab(*tab, Some(at_list(state, browser, to)), true))
            .collect(),
        _ => Err(Error::NotAllowed),
    });
}

/// Whether tabs brought from `from` to `to` go to another profile, or to
/// the other side of their own, and so are made again (`bring_in`).
pub fn crosses_profile(from: &Browser, to: &Browser) -> bool {
    let profile_of = |browser: &Browser| {
        let profile = browser.profile()?;
        Some((profile.id(), profile.kind()))
    };
    profile_of(from) != profile_of(to)
}

/// Moves `moving`, tabs of another Browser of the same profile, to `to`
/// among `browser`'s listed tabs, the first of them shown there. A split or
/// a group that moves whole stays one. When they are all their Browser has,
/// a placeholder stands in for them, and that Browser stays (`placeholder`).
pub fn move_in(
    state: &State,
    browser: &Browser,
    moving: &[BrowserTab],
    to: usize,
) -> Result<(), Error> {
    let Some(from) = moving.first().and_then(|tab| tab.browser()) else {
        return Err(Error::TabUnavailable);
    };
    placeholder::stand_in(state, &from, moving)?;
    browser.move_tabs(moving, Some(at_list(state, browser, to)), true)
}

/// Moves `moving`, a pin's tabs in another Browser of the same profile, and
/// any peek in front of them, to `browser`, the first of them shown there if
/// `activate`. They are pinned, so Chromium puts them among the pinned tabs,
/// and a split stays one. When they are all their Browser has, a placeholder
/// stands in for them, as `move_in` does.
pub fn move_here(
    state: &State,
    browser: &Browser,
    moving: &[BrowserTab],
    activate: bool,
) -> Result<(), Error> {
    let Some(from) = moving.first().and_then(|tab| tab.browser()) else {
        return Err(Error::TabUnavailable);
    };
    placeholder::stand_in(state, &from, moving)?;
    browser.move_tabs(moving, None, activate)
}

/// Moves a split's two tabs to `to`, the first's index among the listed
/// tabs, into `group` (None: out of any), keeping the split. The move
/// leaves the split's group to Chromium, which at a group's edge keeps the
/// split in its own group or out of any, so the group is set after it.
/// Both tabs join or leave together: Chromium keeps a split whose two tabs
/// are grouped in one call, and ends one whose tabs are grouped apart.
pub fn move_split(
    state: &State,
    mt: MainThread,
    browser: &Browser,
    split: TabSplit,
    to: usize,
    group: Option<TabGroup>,
) -> Result<(), Error> {
    split.move_to(at_list(state, browser, to))?;
    let both = in_split(split)?;
    let Some(first) = both.first() else {
        return Ok(());
    };
    if first.state()?.group != group {
        match group {
            Some(group) => group.add(&both)?,
            None => BrowserTab::ungroup(mt, &both)?,
        }
    }
    Ok(())
}

/// Moves a group's tabs to `to`, the first's index among the listed tabs,
/// keeping the group.
pub fn move_group(
    state: &State,
    browser: &Browser,
    group: TabGroup,
    to: usize,
) -> Result<(), Error> {
    group.move_to(at_list(state, browser, to))
}

// Moves `tab` so it is at `to` among the listed tabs.
fn move_alone(state: &State, browser: &Browser, tab: BrowserTab, to: usize) -> Result<(), Error> {
    let last = listed(state, browser).len().saturating_sub(1);
    tab.move_to(at_list(state, browser, to.min(last)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_index_at_maps_listed_indices_past_pinned_tabs() {
        // [pin, pin, listed0, listed1, pin, listed2]
        let listed = [false, false, true, true, false, true];
        assert_eq!(list_index_at(&listed, || 2, 0), 2);
        assert_eq!(list_index_at(&listed, || 2, 1), 3);
        assert_eq!(list_index_at(&listed, || 2, 2), 5);
        // Past the last listed tab lands right after it.
        assert_eq!(list_index_at(&listed, || 2, 3), 6);
        assert_eq!(list_index_at(&listed, || 2, 99), 6);
        // With no listed tabs, lands right after Chromium's pinned prefix.
        assert_eq!(list_index_at(&[false, false, false], || 2, 0), 2);
        assert_eq!(list_index_at(&[], || 0, 0), 0);
    }

    #[test]
    fn run_move_target_moves_past_runs_of_varying_sizes() {
        // Runs: [tab@0 (len 1), split@1 (len 2), group@3 (len 3), tab@6 (len 1)]
        let runs = [(0, 1), (1, 2), (3, 3), (6, 1)];
        // Boundaries return None.
        assert_eq!(run_move_target(&runs, 0, -1), None);
        assert_eq!(run_move_target(&runs, 3, 1), None);
        // Moving tab@0 down past split@1 (len 2): lands at 1 + 2 - 1 = 2.
        assert_eq!(run_move_target(&runs, 0, 1), Some(2));
        // Moving split@1 down past group@3 (len 3): lands at 3 + 3 - 2 = 4.
        assert_eq!(run_move_target(&runs, 1, 1), Some(4));
        // Moving split@1 up past tab@0: lands at 0.
        assert_eq!(run_move_target(&runs, 1, -1), Some(0));
        // Moving group@3 up past split@1: lands at 1.
        assert_eq!(run_move_target(&runs, 2, -1), Some(1));
    }
}
