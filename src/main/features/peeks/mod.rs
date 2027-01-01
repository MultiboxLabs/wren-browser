// Peeks: a tab another opens, drawn in front of it, its back tab, with an
// overlay between them that blocks the back tab, until the person closes it,
// expands it into the list or sets it down in a split beside the page behind.
//
// A tab that opens peeks (`opens_peeks`), a pin's for now, makes one in two
// ways. Its page opens a tab in front, which becomes a peek as it first comes
// (settle.rs). Or it starts going to another origin, by a click or a script,
// and Wren sends that to a new tab in front instead (navigation.rs), which
// then becomes a peek the same way. Any tab makes one from a link
// Shift-clicked in its page, which would open a window (shift_click.rs). The
// rest of the part takes any tab as the tab behind, a pin's or one of the
// list, as Development's Open Peek Tab shows (`open`).
//
// A peek whose page left a pin's tab for another origin, and comes back to the
// pin's, as a login does, takes the pin's tab's place (returning.rs).
//
// Which tab is a peek, and which tab it is in front of, is its role
// (tabs/roles.rs). What the part keeps beside it (`Peeks`) is the tabs
// already judged, each peek's hold on the tabs behind it (hold.rs), the
// Shift-clicks whose tabs have yet to come, and the navigations that left for
// a peek.
// settle.rs follows Chromium's changes with them, and navigation.rs says
// which tabs watch their navigations and what Wren answers each.

mod hold;
mod navigation;
mod returning;
mod settle;
mod shift_click;

pub use navigation::answer as answer_navigation;
pub use returning::{has_returned, take_place};
pub use settle::settle;
pub use shift_click::answer as answer_open_tab;

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use wren::{Browser, BrowserTab, MainThread, NavigationID, SplitLayout};

use crate::app::State;
use crate::features::pins;
use crate::features::tabs::{self, roles};
use crate::features::windows::BrowserWindow;
use crate::ipc;

/// What the part keeps between Chromium's changes.
#[derive(Default)]
pub struct Peeks {
    // The tabs already judged as they first came, so each is judged once,
    // and a peek that became a tab of the list never becomes one again.
    judged: RefCell<HashSet<BrowserTab>>,
    // Each open peek's hold on the tabs behind it, by the peek.
    holds: RefCell<HashMap<BrowserTab, hold::Hold>>,
    // The tab each Shift-click asked for a peek in front of, by its request,
    // until the request's tab comes (shift_click.rs).
    asked: RefCell<HashMap<NavigationID, BrowserTab>>,
    // The last navigation of each tab's page that left for a peek, by the
    // tab, whose peek is opened for it (returning.rs).
    left: RefCell<HashMap<BrowserTab, NavigationID>>,
}

/// Whether `tab` opens peeks from its page's links and its navigations to
/// another origin. Only a pin's tab does for now: nothing yet turns them on
/// for a tab of the list, though a peek in front of one, as a Shift-click
/// opens, behaves as it does in front of a pin's.
pub fn opens_peeks(state: &State, tab: BrowserTab) -> bool {
    roles::pin_of(state, tab).is_some()
}

/// `browser`'s active tab, if it is a peek, which the main menu's Open as
/// Tab expands (`expand_active`) and Escape closes (`close_active`).
pub fn active(state: &State, browser: &Browser) -> Option<BrowserTab> {
    browser
        .active_tab()
        .filter(|tab| roles::behind(state, *tab).is_some())
}

/// Opens `url` in a peek in front of `behind`, one of `browser`'s tabs, as
/// Development's Open Peek Tab does. `behind` needn't open peeks, as this
/// is how a peek is tried in front of any tab. A peek can't have one, and a
/// tab has one at most.
pub fn open(state: &State, browser: &Browser, behind: BrowserTab, url: &str) -> Result<(), String> {
    if !can_have_peek(state, behind) {
        return Err("That tab is a peek, or has one already.".into());
    }
    let tab = browser
        .add_tab(url, None, true)
        .map_err(|error| error.to_string())?;
    roles::peek(state, tab, behind, pointer_over(state, browser)).map_err(|error| error.to_string())
}

/// Closes peek `tab`, as its Close button, a click on its overlay, Close
/// Tab and Escape ask. Its page may ask first. The window's page takes it
/// back into where it came from as it closes, however it closes, by a
/// picture of its last frame. Once it has closed, the tab behind it takes
/// input again and is made active (settle.rs).
pub fn close(state: &State, tab: BrowserTab) -> Result<(), String> {
    behind(state, tab)?;
    tabs::closes::try_close(state, &[tab], tabs::closes::CloseOptions::default());
    Ok(())
}

/// Closes `browser`'s active tab if it is a peek, as Escape in its page
/// asks.
pub fn close_active(state: &State, browser: &Browser) {
    if let Some(tab) = active(state, browser)
        && let Err(error) = close(state, tab)
    {
        eprintln!("Wren could not close the peek: {error}");
    }
}

/// Makes peek `tab` a tab of the list, at its top, and still active, as its
/// Expand button asks. The tab behind it takes input again.
pub fn expand(
    state: &State,
    mt: MainThread,
    browser: &Browser,
    tab: BrowserTab,
) -> Result<(), String> {
    behind(state, tab)?;
    to_list(state, tab);
    tabs::move_tab(state, mt, browser, tab, 0, None).map_err(|error| error.to_string())?;
    tabs::activate(state, tab).map_err(|error| error.to_string())
}

/// Expands `browser`'s active tab if it is a peek, as the main menu's Open
/// as Tab asks. `window`'s page does it as it does for the peek's own Open
/// as Tab button, so the peek grows to fill the tab before `expand` makes
/// it one.
pub fn expand_active(state: &State, window: &BrowserWindow, browser: &Browser) {
    if let Some(tab) = active(state, browser) {
        ipc::send_expand_peek(window, tab);
    }
}

/// Sets peek `tab` down in a split beside the page behind it, as its Split
/// button asks, the page behind on the left and the peek on the right,
/// which stays active. A pin's tab behind leaves its pin (`pins::unlink`),
/// and the split goes to the top of the list. A tab of the list behind
/// makes the split where it is. A peek in front of a split can't, as a
/// split has no third side.
pub fn split(
    state: &State,
    mt: MainThread,
    browser: &Browser,
    tab: BrowserTab,
) -> Result<(), String> {
    let behind = behind(state, tab)?;
    if tabs::split_of(behind).is_some() {
        return Err("A peek in front of a split makes no split.".into());
    }
    let pin = roles::pin_of(state, behind);
    if let Some(pin) = pin {
        pins::unlink(state, browser, pin)?;
    }
    to_list(state, tab);
    let split = behind
        .split_with(tab, SplitLayout::SideBySide)
        .map_err(|error| error.to_string())?;
    if pin.is_some() {
        tabs::move_split(state, mt, browser, split, 0, None).map_err(|error| error.to_string())?;
    }
    tabs::activate(state, tab).map_err(|error| error.to_string())
}

// Where the pointer is over the page of `browser`'s window, in whole points,
// for a peek coming now to grow out of: the link it was opened from, most
// often. None while it is beyond the page, as it is on the menu bar.
fn pointer_over(state: &State, browser: &Browser) -> Option<(i32, i32)> {
    let (x, y) = state.windows.of(browser)?.page.pointer()?;
    Some((x.round() as i32, y.round() as i32))
}

// Whether `tab` can have a peek in front of it: it is no peek, and has none.
fn can_have_peek(state: &State, tab: BrowserTab) -> bool {
    roles::behind(state, tab).is_none() && roles::peek_of(state, tab).is_none()
}

// The tab peek `tab` is in front of, or why there is none.
fn behind(state: &State, tab: BrowserTab) -> Result<BrowserTab, String> {
    roles::behind(state, tab).ok_or_else(|| "That tab is not a peek.".into())
}

// Makes peek `tab` a tab of the list, its hold let go. Unpinned, Chromium
// puts it first among the tabs of the list.
fn to_list(state: &State, tab: BrowserTab) {
    hold::let_go(state, tab);
    roles::release(state, tab);
}
