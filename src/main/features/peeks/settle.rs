// Keeping the peeks right as Chromium changes a Browser's tabs (mod.rs): a
// tab comes for a peek, or a peek or the tab behind it closes, moves or
// becomes active. Each step is its own function, run in the order below, as
// each depends on the roles the one before left.

use wren::{Browser, BrowserTab, Change, ChangeKind, TabFields, TabOpenedAs};

use super::{
    can_have_peek, hold, navigation, opens_peeks, pointer_over, returning, shift_click, to_list,
};
use crate::app::State;
use crate::features::analytics::{self, Event};
use crate::features::tabs::roles;

/// Settles the Browser's peeks after `change`, one of its tabs' changes,
/// and answers whether any tab's role changed with it, or a peek may have
/// returned to where it left from, so that the page is told its tabs again. A
/// change of one tab that leaves its pinning and its split as they were leaves
/// them as they are, unless a peek that may come back to where it left from
/// goes to another page. Any other settles them all:
/// 1. a tab that comes opened in front by a tab of the Browser that opens
///    peeks, or by a Shift-click in one of its tabs, is a peek, unless that
///    tab has one already;
/// 2. a peek that left a pin's page for another origin, and is back on the
///    pin's, takes its tab's place at once if it is not on show. One that is
///    takes it as the page asks, told that it has returned (returning.rs);
/// 3. a peek whose tab behind has closed or is in another Browser, or that
///    Chromium has unpinned, is a tab of the list;
/// 4. a peek that has closed or gone to the list lets go its hold on the
///    tabs behind it, and the tab behind is made active if the peek was;
/// 5. when the tab behind a peek is made active, the peek is made active
///    instead;
/// 6. the tabs behind each peek ignore input;
/// 7. a tab that opens peeks or is behind one watches its navigations, and
///    no other tab does (navigation.rs).
pub fn settle(state: &State, browser: &Browser, change: &Change) -> bool {
    let structure = TabFields::PINNED | TabFields::SPLIT;
    // The page hears whether a peek has returned with its tabs (ipc/tabs.rs).
    let peek_moved = change.tab_fields.contains(TabFields::URL)
        && change
            .tab
            .is_some_and(|tab| returning::left_from(state, tab).is_some());
    if change.kind == ChangeKind::Tab && !change.tab_fields.intersects(structure) && !peek_moved {
        return false;
    }
    let all = crate::features::tabs::all(browser);
    let mut changed = peek_moved;
    changed |= judge_new(state, browser, &all);
    returning::forget_closed(state);
    changed |= returning::take_places_unseen(state, browser);
    changed |= release_stranded(state, browser);
    hold::end_released(state);
    hold::keep_in_front(state, browser);
    hold::hold_behind(state, browser);
    navigation::watch(state, &all);
    changed
}

// Judges each of `tabs` the first time it comes, and makes one that comes
// for a peek a peek, in front of a tab of `browser` that has none, from
// where the pointer is. Whether any became one.
fn judge_new(state: &State, browser: &Browser, tabs: &[BrowserTab]) -> bool {
    let seen: Vec<BrowserTab> = state.peeks.judged.borrow().iter().copied().collect();
    let dead: Vec<BrowserTab> = seen
        .into_iter()
        .filter(|tab| tab.browser().is_none())
        .collect();
    let fresh: Vec<BrowserTab> = {
        let mut judged = state.peeks.judged.borrow_mut();
        for tab in dead {
            judged.remove(&tab);
        }
        tabs.iter()
            .copied()
            .filter(|tab| judged.insert(*tab))
            .collect()
    };
    shift_click::forget_closed(&state.peeks);
    let mut changed = false;
    for tab in fresh {
        if !roles::is_listed(state, tab) {
            continue;
        }
        let Some(behind) = peek_behind(state, tab)
            .filter(|behind| behind.browser().as_ref() == Some(browser))
            .filter(|behind| can_have_peek(state, *behind))
        else {
            continue;
        };
        match roles::peek(state, tab, behind, pointer_over(state, browser)) {
            Ok(()) => {
                analytics::record(state, Event::PeekOpened);
                changed = true;
            }
            Err(error) => eprintln!("Wren could not make a peek: {error:?}"),
        }
    }
    changed
}

// The tab that new tab `tab` comes to be a peek in front of, if it does: one
// a Shift-click asked for (shift_click.rs), or one that opens peeks and
// opened it in front, as a link with `target=_blank` or Wren's answer to a
// navigation does.
fn peek_behind(app: &State, tab: BrowserTab) -> Option<BrowserTab> {
    if let Some(behind) = shift_click::take_asked(&app.peeks, tab) {
        return Some(behind);
    }
    let state = tab.state().ok()?;
    let opener = state
        .opened_by
        .filter(|_| state.opened_as == TabOpenedAs::ForegroundTab)?;
    opens_peeks(app, opener).then_some(opener)
}

// Makes each peek of `browser` whose tab behind has closed or is in another
// Browser, or that Chromium has unpinned, a tab of the list, at its top, so
// a page the person was reading is never lost. Whether any did.
fn release_stranded(state: &State, browser: &Browser) -> bool {
    let mut changed = false;
    for (tab, behind) in roles::peeks(state, browser) {
        let stays = behind.browser().as_ref() == Some(browser)
            && tab.state().is_ok_and(|state| state.pinned);
        if !stays {
            to_list(state, tab);
            changed = true;
        }
    }
    changed
}
