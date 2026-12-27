// What an open peek holds on the tabs behind it: a lock on their input
// (tabs/input.rs), so the overlay is all they take, and the tab behind
// itself, which is made active again if the peek closes while it is.
// settle.rs keeps the holds as Chromium changes the tabs, and an action that
// sends a peek to the list lets its hold go (mod.rs).

use wren::{Browser, BrowserTab};

use crate::app::State;
use crate::features::tabs::input::{self, InputLock};
use crate::features::tabs::{self, roles};

/// An open peek's hold on the tabs behind it.
pub(super) struct Hold {
    // The tab it is in front of.
    behind: BrowserTab,
    // The tabs whose input it locks: the tab behind, and the other of its
    // split.
    locked: Vec<BrowserTab>,
    // It was its Browser's active tab at the last change, so the tab behind
    // it is made active if it closes.
    active: bool,
}

/// Makes each of `browser`'s peeks active in place of the tabs behind it,
/// should one of them be, as the tab behind a peek is never shown alone.
pub(super) fn keep_in_front(state: &State, browser: &Browser) {
    let Some(active) = browser.active_tab() else {
        return;
    };
    for (tab, behind) in roles::peeks(state, browser) {
        if tabs::with_split(behind).contains(&active) {
            // It fails only for a tab that has closed.
            let _ = tabs::activate(state, tab);
        }
    }
}

/// Holds a lock on the input of the tabs behind each of `browser`'s peeks,
/// following the tab behind into a split or out of one, and notes whether
/// the peek is active.
pub(super) fn hold_behind(state: &State, browser: &Browser) {
    let active = browser.active_tab();
    let peeks: Vec<(BrowserTab, BrowserTab, Vec<BrowserTab>)> = roles::peeks(state, browser)
        .into_iter()
        .map(|(tab, behind)| (tab, behind, tabs::with_split(behind)))
        .collect();
    let mut unlock = Vec::new();
    let mut lock = Vec::new();
    {
        let mut holds = state.peeks.holds.borrow_mut();
        for (tab, behind, locked) in peeks {
            let hold = holds.entry(tab).or_insert_with(|| Hold {
                behind,
                locked: Vec::new(),
                active: false,
            });
            for gone in hold.locked.iter().filter(|each| !locked.contains(each)) {
                unlock.push(*gone);
            }
            lock.extend(locked.iter().copied());
            hold.locked = locked;
            hold.active = active == Some(tab);
        }
    }
    for gone in unlock {
        input::set_on_tab(state, gone, InputLock::Peek, false);
    }
    for each in lock {
        input::set_on_tab(state, each, InputLock::Peek, true);
    }
}

/// Lets go the hold of each peek that has closed, or is no longer a peek,
/// in any Browser. The tab behind one that closed while it was active is
/// made active.
pub(super) fn end_released(state: &State) {
    let held: Vec<BrowserTab> = state.peeks.holds.borrow().keys().copied().collect();
    let ended: Vec<BrowserTab> = held
        .into_iter()
        .filter(|tab| roles::behind(state, *tab).is_none() || tab.browser().is_none())
        .collect();
    for tab in ended {
        let closed = tab.browser().is_none();
        if let Some(hold) = let_go(state, tab)
            && closed
            && hold.active
        {
            // It fails only for a tab that has closed too.
            let _ = tabs::activate(state, hold.behind);
        }
    }
}

/// Lets go peek `tab`'s hold on the tabs behind it, as it closes or is no
/// longer a peek, and answers the hold it had.
pub(super) fn let_go(state: &State, tab: BrowserTab) -> Option<Hold> {
    let hold = state.peeks.holds.borrow_mut().remove(&tab)?;
    for locked in &hold.locked {
        input::set_on_tab(state, *locked, InputLock::Peek, false);
    }
    Some(hold)
}
