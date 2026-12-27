// The tokens a drag of the list's tabs carries to another window. A drag's
// data is open to whatever it is dropped on, a website too, and a website
// may start a drag that says anything, so the sidebar of another window
// names what it was dropped by these alone: each tab and group of the list
// has one, which the page of its own window is told with it
// (ipc/tabs.rs, ipc/groups.rs), and no website ever is. A drop on its own
// window's sidebar is named by what that page itself picked up.
//
// Once a drag ends, wherever it was dropped, its tokens are renewed: one a
// website read from a drag dropped on it moves nothing. The window a drag
// is dropped in and the one it started in tell the app in either order, so
// a renewed token still names its tab or group for a moment (`GRACE`).

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Write;
use std::rc::Rc;
use std::time::Duration;

use serde::Deserialize;
use ts_rs::TS;
use wren::{Browser, BrowserTab, MainThread, TabGroup};

use super::{ItemRef, Listed};
use crate::app::State;
use crate::ipc::TabChanges;

/// How long a renewed token still names its tab or group, for the drop
/// that comes after its drag's end.
const GRACE: Duration = Duration::from_secs(2);

/// The tokens carried across windows while dragging listed tabs and groups.
#[derive(Default)]
pub(crate) struct Carry {
    // Each tab's and group's token, made as a page is first told it.
    tokens: RefCell<HashMap<Listed, String>>,
    // What each token names: the tokens above, and those renewed within
    // `GRACE`.
    named: RefCell<HashMap<String, Listed>>,
}

/// An item a move names: as the page knows it, or, dropped from another
/// window's sidebar, by the token its drag carried.
#[derive(Deserialize, TS)]
#[serde(untagged)]
#[ts(rename = "MovingRef")]
pub enum Moving {
    Carried { carried: String },
    Item(ItemRef),
}

impl Moving {
    // The item it names; a token, once its drag is long over, names none.
    pub(super) fn item(self, state: &State) -> Result<ItemRef, String> {
        match self {
            Moving::Carried { carried } => {
                item_of(state, &carried).ok_or_else(|| "The drag has ended.".into())
            }
            Moving::Item(item) => Ok(item),
        }
    }
}

/// The token of `tab`, made if it has none; none if no token can be made,
/// and then it moves to no other window.
pub fn tab_token(state: &State, tab: BrowserTab) -> Option<String> {
    token(state, Listed::Tab(tab))
}

/// The token of `group`, as `tab_token`.
pub fn group_token(state: &State, group: TabGroup) -> Option<String> {
    token(state, Listed::Group(group))
}

/// The tab or group `token` names, if it is one still.
pub fn item_of(state: &State, token: &str) -> Option<ItemRef> {
    named(state, token).map(Listed::item)
}

fn token(state: &State, item: Listed) -> Option<String> {
    if let Some(token) = state.sidebar.carry.tokens.borrow().get(&item).cloned() {
        return Some(token);
    }
    let token = new_token()?;
    state
        .sidebar
        .carry
        .tokens
        .borrow_mut()
        .insert(item, token.clone());
    state
        .sidebar
        .carry
        .named
        .borrow_mut()
        .insert(token.clone(), item);
    Some(token)
}

fn named(state: &State, token: &str) -> Option<Listed> {
    state.sidebar.carry.named.borrow().get(token).copied()
}

/// Renews the tokens of a drag that ended, and tells each window whose tabs
/// and groups they named the new ones. The old ones go after `GRACE`.
pub fn renew(state: &Rc<State>, mt: MainThread, tokens: Vec<String>) {
    let mut told: Vec<(Browser, TabChanges)> = Vec::new();
    for token in &tokens {
        let Some(item) = named(state, token) else {
            continue;
        };
        // Unless it was renewed already, and has another now.
        let current = state.sidebar.carry.tokens.borrow().get(&item) == Some(token);
        let Some(browser) = item.browser().filter(|_| current) else {
            continue;
        };
        state.sidebar.carry.tokens.borrow_mut().remove(&item);
        let at = match told.iter().position(|(each, _)| *each == browser) {
            Some(at) => at,
            None => {
                told.push((browser, TabChanges::default()));
                told.len() - 1
            }
        };
        match item {
            Listed::Tab(tab) => told[at].1.hear_tab(tab),
            Listed::Group(_) => told[at].1.hear_group(),
        }
    }
    let weak = Rc::downgrade(state);
    mt.after(GRACE, move |_| {
        let Some(state) = weak.upgrade() else { return };
        let mut named = state.sidebar.carry.named.borrow_mut();
        for token in &tokens {
            named.remove(token);
        }
    });
    for (browser, changes) in told {
        if let Some(window) = state.windows.of(&browser) {
            changes.send(state, &window, &browser);
        }
    }
}

/// Forgets the tokens of tabs and groups that have gone.
pub fn forget_gone(state: &State) {
    let items: Vec<_> = state
        .sidebar
        .carry
        .tokens
        .borrow()
        .keys()
        .copied()
        .collect();
    let gone_items: Vec<_> = items
        .into_iter()
        .filter(|item| item.browser().is_none())
        .collect();
    if !gone_items.is_empty() {
        let mut tokens = state.sidebar.carry.tokens.borrow_mut();
        for item in gone_items {
            tokens.remove(&item);
        }
    }
    let named: Vec<_> = state
        .sidebar
        .carry
        .named
        .borrow()
        .iter()
        .map(|(token, item)| (token.clone(), *item))
        .collect();
    let gone_named: Vec<String> = named
        .into_iter()
        .filter(|(_, item)| item.browser().is_none())
        .map(|(token, _)| token)
        .collect();
    if !gone_named.is_empty() {
        let mut map = state.sidebar.carry.named.borrow_mut();
        for token in gone_named {
            map.remove(&token);
        }
    }
}

// 128 random bits, as hexadecimal.
fn new_token() -> Option<String> {
    let mut bytes = [0u8; 16];
    if let Err(error) = getrandom::fill(&mut bytes) {
        eprintln!("Wren could not make a drag's token: {error}");
        return None;
    }
    let token = bytes
        .iter()
        .fold(String::with_capacity(32), |mut text, byte| {
            let _ = write!(text, "{byte:02x}");
            text
        });
    Some(token)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_token_generates_unique_32_char_lowercase_hex() {
        let first = new_token().unwrap();
        let second = new_token().unwrap();
        assert_eq!(first.len(), 32);
        assert!(
            first
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        );
        assert_ne!(first, second);
        assert!(Carry::default().named.borrow().get(&first).is_none());
    }
}
