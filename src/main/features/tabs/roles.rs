// What each tab is: a tab of the sidebar's list, its Browser's placeholder
// (placeholder.rs), a pin's (pins/), a peek in front of another tab
// (peeks/), or one that is leaving, closing for a pin that has gone from its
// Browser. This table is the one place that says
// so, and a tab it does not hold is a tab of the list. So the list shows
// every tab but those the table names, and no tab is open and drawn nowhere
// because two places disagreed about it.
//
// A pin's tab holds a claim, its one reference to the pin: nothing else
// says which tabs are open for which pin. Chromium's own pinning follows
// the role, as a claim is made or given up: a tab of the list is not
// pinned, and every other is, which keeps it out of the list's order.
// Nothing reads Chromium's pinning to tell what a tab is.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use wren::{Browser, BrowserTab, Error};

use crate::app::State;
use crate::db::PinId;

/// What a tab is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// A tab of the sidebar's list.
    Listed,
    /// Its Browser's placeholder, which the page neither lists nor shows.
    Placeholder,
    /// Open for one side of a pin, and drawn on the pin's row.
    Pin(Claim),
    /// A peek: opened by `behind`, and drawn in front of it, its favicon on
    /// `behind`'s row, until it closes or becomes a tab of the list
    /// (peeks/). `from` is where the pointer was over its window's page as
    /// it came, in points from the page's top left, which the page grows it
    /// out of and shrinks it back into.
    Peek {
        behind: BrowserTab,
        from: Option<(i32, i32)>,
    },
    /// Closing for a pin that has gone from its Browser, did not open, or is
    /// another tab's now, and drawn nowhere until it has closed. A close that
    /// fails or that a page refuses ends it (`let_go` and `close_left` in
    /// pins/closing.rs), so it never lasts.
    Leaving,
}

/// A tab's reference to the pin it is open for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Claim {
    pub pin: PinId,
    /// Which of the pin's pages it is open for: 0, or 1 for a split pin's
    /// second.
    pub side: usize,
    /// The pin's tabs in this Browser are closing, all or none
    /// (`pins::close`). A split pin that has lost one of them then waits
    /// for the other to go, and does not keep it as the pin's.
    pub closing: bool,
}

// A tab's role, and for a pin's tab its persistent ID, read as it claims:
// a closed tab has none to read.
struct Held {
    role: Role,
    persistent: String,
}

/// The sole table of what each tab is, and which pin each closed pin tab
/// belonged to for Reopen Closed Tab.
#[derive(Clone, Default)]
pub(crate) struct Roles(Rc<Inner>);

#[derive(Default)]
struct Inner {
    // By tab, whose ID is the app's own whichever Browser it is in. A tab
    // of the list has no entry.
    roles: RefCell<HashMap<BrowserTab, Held>>,
    // The pin each closed tab was open for, by the tab's persistent ID,
    // which Reopen Closed Tab brings it back with.
    closed: RefCell<HashMap<String, PinId>>,
}

impl Roles {
    /// Releases `tab` directly from a cloned `Roles` handle (for `'static`
    /// callbacks that start from `&State`).
    pub(crate) fn release_tab(&self, tab: BrowserTab) {
        self.0.roles.borrow_mut().remove(&tab);
        if let Err(error) = set_pinned(tab, false) {
            eprintln!("Wren could not unpin a tab: {error:?}");
        }
    }

    /// Marks `pin`'s tabs in `browser` as closing or no longer, from a cloned
    /// `Roles` handle.
    pub(crate) fn set_pin_closing(&self, browser: &Browser, pin: PinId, closing: bool) {
        let mut roles = self.0.roles.borrow_mut();
        for tab in super::all(browser) {
            if let Some(Held {
                role: Role::Pin(claim),
                ..
            }) = roles.get_mut(&tab)
                && claim.pin == pin
            {
                claim.closing = closing;
            }
        }
    }
}

/// What `tab` is.
pub fn of(state: &State, tab: BrowserTab) -> Role {
    state
        .tabs
        .roles
        .0
        .roles
        .borrow()
        .get(&tab)
        .map_or(Role::Listed, |held| held.role)
}

/// Whether `tab` is a tab of the sidebar's list.
pub fn is_listed(state: &State, tab: BrowserTab) -> bool {
    of(state, tab) == Role::Listed
}

/// Whether a tab with `role` should be pinned in Chromium (kept out of the
/// sidebar list's order and session).
pub fn expects_pinned(role: Role) -> bool {
    role != Role::Listed
}

/// The URLs of every `Role::Leaving` tab across `browsers`.
pub fn leaving_urls(state: &State, browsers: &[Browser]) -> Vec<String> {
    browsers
        .iter()
        .flat_map(super::all)
        .filter(|tab| of(state, *tab) == Role::Leaving)
        .map(BrowserTab::url)
        .collect()
}

/// The pin `tab` is open for, if it is a pin's.
pub fn pin_of(state: &State, tab: BrowserTab) -> Option<PinId> {
    match of(state, tab) {
        Role::Pin(claim) => Some(claim.pin),
        _ => None,
    }
}

/// Makes `tab` its Browser's placeholder: Chromium pins it, and keeps it out
/// of the session, as each Browser is given one (placeholder.rs).
pub fn hold(state: &State, tab: BrowserTab) -> Result<(), Error> {
    set_pinned(tab, true)?;
    set(state, tab, Role::Placeholder, String::new());
    Ok(())
}

/// Every Browser's placeholder.
pub fn placeholders(state: &State) -> Vec<BrowserTab> {
    let roles = state.tabs.roles.0.roles.borrow();
    let held = roles
        .iter()
        .filter(|(_, held)| held.role == Role::Placeholder);
    held.map(|(tab, _)| *tab).collect()
}

/// Makes `tab` the tab open for `side` of `pin`: Chromium pins it, and
/// keeps it out of the session, as a pin's tab never lasts. A split's two
/// claim while they are in no split, as Chromium ends a split one side of
/// which is pinned alone.
pub fn claim(state: &State, tab: BrowserTab, pin: PinId, side: usize) -> Result<(), Error> {
    set_pinned(tab, true)?;
    let persistent = tab.persistent_id();
    state.tabs.roles.0.closed.borrow_mut().remove(&persistent);
    let claim = Claim {
        pin,
        side,
        closing: false,
    };
    set(state, tab, Role::Pin(claim), persistent);
    Ok(())
}

/// Makes `tab` the peek in front of `behind`, come from `from` (`Role::Peek`):
/// Chromium pins it, and keeps it out of the session, as a peek never lasts.
pub fn peek(
    state: &State,
    tab: BrowserTab,
    behind: BrowserTab,
    from: Option<(i32, i32)>,
) -> Result<(), Error> {
    set_pinned(tab, true)?;
    set(state, tab, Role::Peek { behind, from }, String::new());
    Ok(())
}

/// The tab `tab` is in front of, if it is a peek.
pub fn behind(state: &State, tab: BrowserTab) -> Option<BrowserTab> {
    match of(state, tab) {
        Role::Peek { behind, .. } => Some(behind),
        _ => None,
    }
}

/// Where peek `tab` came from over its window's page (`Role::Peek`), if it
/// is a peek and the pointer was over the page.
pub fn peek_from(state: &State, tab: BrowserTab) -> Option<(i32, i32)> {
    match of(state, tab) {
        Role::Peek { from, .. } => from,
        _ => None,
    }
}

/// The peek in front of `behind`, if it has one.
pub fn peek_of(state: &State, behind: BrowserTab) -> Option<BrowserTab> {
    state
        .tabs
        .roles
        .0
        .roles
        .borrow()
        .iter()
        .find_map(|(tab, held)| match held.role {
            Role::Peek { behind: of, .. } if of == behind => Some(*tab),
            _ => None,
        })
}

/// The Browser's peeks, in its order, each with the tab it is in front of.
pub fn peeks(state: &State, browser: &Browser) -> Vec<(BrowserTab, BrowserTab)> {
    super::all(browser)
        .into_iter()
        .filter_map(|tab| Some((tab, behind(state, tab)?)))
        .collect()
}

/// Makes `tab` a tab of the list: it has no role, and Chromium unpins it,
/// back in the session.
pub fn release(state: &State, tab: BrowserTab) {
    state.tabs.roles.release_tab(tab);
}

/// Makes a pin's tab, or one made for a pin that did not open, one that is
/// leaving: it gives up any claim, and is pinned until it has closed. Whoever
/// closes it releases it if it stays open (`let_go` and `close_left` in
/// pins/closing.rs).
pub fn leave(state: &State, tab: BrowserTab) {
    if !expects_pinned(of(state, tab))
        && let Err(error) = set_pinned(tab, true)
    {
        eprintln!("Wren could not pin a leaving tab: {error:?}");
    }
    set(state, tab, Role::Leaving, String::new());
}

/// Changes the claim of `tab` with `change`, if it is a pin's.
pub fn update_claim(state: &State, tab: BrowserTab, change: impl FnOnce(&mut Claim)) {
    if let Some(Held {
        role: Role::Pin(claim),
        ..
    }) = state.tabs.roles.0.roles.borrow_mut().get_mut(&tab)
    {
        change(claim);
    }
}

/// The Browser's tabs that are pins', in its order, each with its claim.
pub fn claims(state: &State, browser: &Browser) -> Vec<(BrowserTab, Claim)> {
    super::all(browser)
        .into_iter()
        .filter_map(|tab| match of(state, tab) {
            Role::Pin(claim) => Some((tab, claim)),
            _ => None,
        })
        .collect()
}

/// The tabs open for `pin`, in every Browser, each with its claim.
pub fn claims_of(state: &State, pin: PinId) -> Vec<(BrowserTab, Claim)> {
    let roles = state.tabs.roles.0.roles.borrow();
    let claims = roles.iter().filter_map(|(tab, held)| match held.role {
        Role::Pin(claim) if claim.pin == pin => Some((*tab, claim)),
        _ => None,
    });
    claims.collect()
}

/// The pins that have a tab open, in any Browser.
pub fn claimed_pins(state: &State) -> HashSet<PinId> {
    let roles = state.tabs.roles.0.roles.borrow();
    let pins = roles.values().filter_map(|held| match held.role {
        Role::Pin(claim) => Some(claim.pin),
        _ => None,
    });
    pins.collect()
}

/// Forgets the tabs that have closed. A pin's is remembered by its
/// persistent ID, for when Reopen Closed Tab brings it back
/// (`closed_pin`).
pub fn forget_closed(state: &State) {
    let tabs: Vec<BrowserTab> = state.tabs.roles.0.roles.borrow().keys().copied().collect();
    let gone: Vec<BrowserTab> = tabs
        .into_iter()
        .filter(|tab| tab.browser().is_none())
        .collect();
    if gone.is_empty() {
        return;
    }
    let mut closed = state.tabs.roles.0.closed.borrow_mut();
    let mut roles = state.tabs.roles.0.roles.borrow_mut();
    for tab in gone {
        if let Some(held) = roles.remove(&tab)
            && let Role::Pin(claim) = held.role
        {
            closed.insert(held.persistent, claim.pin);
        }
    }
}

/// The pin the tab with persistent ID `tab` was open for when it closed,
/// if it was one's.
pub fn closed_pin(state: &State, tab: &str) -> Option<PinId> {
    state.tabs.roles.0.closed.borrow().get(tab).copied()
}

fn set(state: &State, tab: BrowserTab, role: Role, persistent: String) {
    state
        .tabs
        .roles
        .0
        .roles
        .borrow_mut()
        .insert(tab, Held { role, persistent });
}

// Pins `tab` in Chromium, out of the session, or unpins it, back in it.
fn set_pinned(tab: BrowserTab, pinned: bool) -> Result<(), Error> {
    tab.set_pinned(pinned)?;
    tab.set_session_excluded(pinned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expects_pinned_matches_every_role_but_listed() {
        assert!(!expects_pinned(Role::Listed));
        assert!(expects_pinned(Role::Placeholder));
        assert!(expects_pinned(Role::Pin(Claim {
            pin: 1,
            side: 0,
            closing: false,
        })));
        assert!(expects_pinned(Role::Leaving));
    }
}
