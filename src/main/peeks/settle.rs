// Keeping the peeks right as Chromium changes a Browser's tabs (mod.rs): a
// tab comes for a peek, or a peek or the tab behind it closes, moves or
// becomes active. Each step is its own function, run in the order below, as
// each depends on the roles the one before left.

use wren::{Browser, BrowserTab, Change, ChangeKind, TabFields, TabOpenedAs};

use super::{
    Peeks, can_have_peek, hold, navigation, opens_peeks, pointer_over, shift_click, to_list,
};
use crate::app::State;
use crate::tabs::roles;

/// Settles the Browser's peeks after `change`, one of its tabs' changes,
/// and answers whether any tab's role changed with it, so that the page is
/// told its tabs again. A change of one tab that leaves its pinning and its
/// split as they were leaves them as they are. Any other settles them all:
/// 1. a tab that comes opened in front by a tab of the Browser that opens
///    peeks, or by a Shift-click in one of its tabs, is a peek, unless that
///    tab has one already;
/// 2. a peek whose tab behind has closed or is in another Browser, or that
///    Chromium has unpinned, is a tab of the list;
/// 3. a peek that has closed or gone to the list lets go its hold on the
///    tabs behind it, and the tab behind is made active if the peek was;
/// 4. when the tab behind a peek is made active, the peek is made active
///    instead;
/// 5. the tabs behind each peek ignore input;
/// 6. a tab that opens peeks or is behind one watches its navigations, and
///    no other tab does (navigation.rs).
pub fn settle(state: &State, browser: &Browser, change: &Change) -> bool {
    let structure = TabFields::PINNED | TabFields::SPLIT;
    if change.kind == ChangeKind::Tab && !change.tab_fields.intersects(structure) {
        return false;
    }
    let peeks = &state.peeks;
    let all = browser.tabs();
    let mut changed = judge_new(state, browser, &all);
    changed |= release_stranded(peeks, browser);
    hold::end_released(peeks);
    hold::keep_in_front(browser);
    hold::hold_behind(peeks, browser);
    navigation::watch(&all);
    changed
}

// Judges each of `tabs` the first time it comes, and makes one that comes
// for a peek a peek, in front of a tab of `browser` that has none, from
// where the pointer is. Whether any became one.
fn judge_new(state: &State, browser: &Browser, tabs: &[BrowserTab]) -> bool {
    let mut judged = state.peeks.judged.borrow_mut();
    judged.retain(|tab| tab.browser().is_some());
    shift_click::forget_closed(&state.peeks);
    let mut changed = false;
    for tab in tabs {
        if !judged.insert(*tab) || !roles::is_listed(*tab) {
            continue;
        }
        let Some(behind) = peek_behind(&state.peeks, *tab)
            .filter(|behind| behind.browser().as_ref() == Some(browser))
            .filter(|behind| can_have_peek(*behind))
        else {
            continue;
        };
        match roles::peek(*tab, behind, pointer_over(state, browser)) {
            Ok(()) => changed = true,
            Err(error) => eprintln!("Wren could not make a peek: {error:?}"),
        }
    }
    changed
}

// The tab that new tab `tab` comes to be a peek in front of, if it does: one
// a Shift-click asked for (shift_click.rs), or one that opens peeks and
// opened it in front, as a link with `target=_blank` or Wren's answer to a
// navigation does.
fn peek_behind(peeks: &Peeks, tab: BrowserTab) -> Option<BrowserTab> {
    if let Some(behind) = shift_click::take_asked(peeks, tab) {
        return Some(behind);
    }
    let state = tab.state().ok()?;
    let opener = state
        .opened_by
        .filter(|_| state.opened_as == TabOpenedAs::ForegroundTab)?;
    opens_peeks(opener).then_some(opener)
}

// Makes each peek of `browser` whose tab behind has closed or is in another
// Browser, or that Chromium has unpinned, a tab of the list, at its top, so
// a page the person was reading is never lost. Whether any did.
fn release_stranded(peeks: &Peeks, browser: &Browser) -> bool {
    let mut changed = false;
    for (tab, behind) in roles::peeks(browser) {
        let stays = behind.browser().as_ref() == Some(browser)
            && tab.state().is_ok_and(|state| state.pinned);
        if !stays {
            to_list(peeks, tab);
            changed = true;
        }
    }
    changed
}
