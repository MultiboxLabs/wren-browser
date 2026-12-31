// What the Browser Visualiser shows (features/visualiser.rs): every window,
// the Browsers in it, and their tabs as Chromium has them, beside what Wren
// takes each to be. It asks Chromium and the app afresh each time, and keeps
// nothing, so it can't agree with a mistake in what the pages were told.

use std::rc::Rc;

use serde::Serialize;
use ts_rs::TS;
use wren::{Browser, BrowserTab, DevTools, MainThread, ProfileKind, TabAlerts, TabCrash};

use super::contract::{contract, on};
use super::page::PageRef;
use super::window::handle_page_window;
use crate::app::State;
use crate::db::{PinId, SpaceRow};
use crate::features::tabs;
use crate::features::tabs::roles::{self, Role};
use crate::features::windows::{BrowserWindow, Place};
use crate::platform::PageWindow;

contract! {
    /// Every window, its Browsers and their tabs, as they are now. The page
    /// asks again and again, as no one message covers all that it shows.
    call GetWindows = "visualiser.windows" {} -> Vec<VisualisedWindow>;
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VisualisedWindow {
    /// Its own among them, of any kind.
    id: String,
    kind: VisualisedWindowKind,
    /// It is the key window of the app in front.
    active: bool,
    /// It waits for its Browsers to close.
    closing: bool,
    /// The place it shows, as its Browsers' `place` has it.
    place: Option<String>,
    /// In the order of their spaces.
    browsers: Vec<VisualisedBrowser>,
}

#[derive(Clone, Copy, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum VisualisedWindowKind {
    Tabbed,
    MiniWren,
    DevTools,
    /// No window: the Browsers that none shows, which should not last.
    Missing,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VisualisedBrowser {
    id: i32,
    /// Chromium's type of it.
    kind: String,
    /// What it is for in its window: a space's ID, or a profile's after `p:`,
    /// or `o:` for its off-the-record side.
    place: Option<String>,
    /// The name of its space, if it is for one.
    space_name: Option<String>,
    profile: Option<String>,
    off_the_record: bool,
    /// It is the one its window shows.
    front: bool,
    /// What Chromium's session keeps with it.
    session_tag: String,
    /// In Chromium's order.
    tabs: Vec<VisualisedTab>,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct VisualisedTab {
    id: i32,
    persistent_id: String,
    title: String,
    url: String,
    /// It is its Browser's active tab.
    active: bool,
    role: VisualisedRole,
    /// The pin it is open for, and which of the pin's pages it has.
    pin: Option<PinId>,
    pin_side: Option<usize>,
    /// The tab it is a peek in front of.
    behind: Option<i32>,
    pinned: bool,
    /// Whether its role has Chromium pin it.
    expects_pinned: bool,
    session_excluded: bool,
    loading: bool,
    /// Its page was let go to free its memory.
    discarded: bool,
    /// Its page waits to load until it is shown, discarded or not.
    unloaded: bool,
    crashed: bool,
    audible: bool,
    muted: bool,
    dev_tools: bool,
    ignores_input: bool,
    group: Option<String>,
    split: Option<String>,
    opened_by: Option<i32>,
    /// In milliseconds since 1970, or 0 if it never was.
    last_active: i64,
}

/// What a tab is (`Role`, tabs/roles.rs).
#[derive(Clone, Copy, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum VisualisedRole {
    Listed,
    Placeholder,
    Pin,
    Peek,
    Leaving,
}

pub fn handle_visualiser(window: &Rc<PageWindow>, state: &Rc<State>, mt: MainThread) {
    let page = handle_page_window(window, state, mt);
    on(&window.web_view, &page, move |page, _: GetWindows| {
        Ok(windows(&*page.app()?, mt))
    });
}

// The app's windows, oldest first, then undocked DevTools', then the Browsers
// that Chromium has open and no window shows.
fn windows(state: &State, mt: MainThread) -> Vec<VisualisedWindow> {
    let spaces = state.db.list_spaces().unwrap_or_else(|error| {
        eprintln!("Wren could not read the spaces to show: {error}");
        Vec::new()
    });
    let mut windows: Vec<VisualisedWindow> = state
        .windows
        .all()
        .iter()
        .map(|window| window_of(state, &spaces, window))
        .collect();
    let dev_tools = state.windows.devtools.browsers();
    windows.extend(dev_tools.iter().map(|browser| {
        let id = format!("devTools:{}", browser.id());
        window_without_place(state, id, VisualisedWindowKind::DevTools, &[browser])
    }));
    let every = mt.browsers();
    let missing: Vec<&Browser> = every
        .iter()
        .filter(|browser| state.windows.of(browser).is_none() && !dev_tools.contains(browser))
        .collect();
    if !missing.is_empty() {
        let id = "missing".to_owned();
        windows.push(window_without_place(
            state,
            id,
            VisualisedWindowKind::Missing,
            &missing,
        ));
    }
    windows
}

fn window_of(state: &State, spaces: &[SpaceRow], window: &BrowserWindow) -> VisualisedWindow {
    let mut browsers: Vec<(Browser, Option<Place>)> = window
        .browsers()
        .into_iter()
        .map(|browser| (browser.clone(), window.place_of(&browser)))
        .collect();
    // A window keeps them in no order. One for no space known comes last.
    browsers.sort_by_key(|(browser, place)| {
        let space = place.as_ref().and_then(Place::space);
        let at = spaces.iter().position(|row| Some(row.id) == space);
        (at.unwrap_or(spaces.len()), browser.id())
    });
    VisualisedWindow {
        id: window.id.0.to_string(),
        kind: if window.is_mini_wren() {
            VisualisedWindowKind::MiniWren
        } else {
            VisualisedWindowKind::Tabbed
        },
        active: window.page.is_active(),
        closing: window.is_closing(),
        place: window.place().map(|place| place.to_string()),
        browsers: browsers
            .iter()
            .map(|(browser, place)| {
                let front = window.is_front(browser);
                browser_of(state, spaces, browser, place.as_ref(), front)
            })
            .collect(),
    }
}

fn window_without_place(
    state: &State,
    id: String,
    kind: VisualisedWindowKind,
    browsers: &[&Browser],
) -> VisualisedWindow {
    VisualisedWindow {
        id,
        kind,
        active: false,
        closing: false,
        place: None,
        browsers: browsers
            .iter()
            .map(|browser| browser_of(state, &[], browser, None, false))
            .collect(),
    }
}

fn browser_of(
    state: &State,
    spaces: &[SpaceRow],
    browser: &Browser,
    place: Option<&Place>,
    front: bool,
) -> VisualisedBrowser {
    let space = place.and_then(Place::space);
    let profile = browser.profile();
    let active = browser.active_tab();
    VisualisedBrowser {
        id: browser.id(),
        kind: format!("{:?}", browser.browser_type()),
        place: place.map(|place| place.to_string()),
        space_name: spaces
            .iter()
            .find(|row| Some(row.id) == space)
            .map(|row| row.name.clone()),
        off_the_record: profile
            .as_ref()
            .is_some_and(|profile| profile.kind() == ProfileKind::OffTheRecord),
        profile: profile.map(|profile| profile.id()),
        front,
        session_tag: browser.session_tag(),
        tabs: tabs::all(browser)
            .into_iter()
            .filter_map(|tab| tab_of(state, tab, active == Some(tab)))
            .collect(),
    }
}

// None for a tab that has just gone.
fn tab_of(state: &State, tab: BrowserTab, active: bool) -> Option<VisualisedTab> {
    let info = tab.info().ok()?;
    let now = info.state;
    let role = roles::of(state, tab);
    let (kind, claim, behind) = match role {
        Role::Listed => (VisualisedRole::Listed, None, None),
        Role::Placeholder => (VisualisedRole::Placeholder, None, None),
        Role::Pin(claim) => (VisualisedRole::Pin, Some(claim), None),
        Role::Peek { behind, .. } => (VisualisedRole::Peek, None, Some(behind.id())),
        Role::Leaving => (VisualisedRole::Leaving, None, None),
    };
    Some(VisualisedTab {
        id: tab.id(),
        persistent_id: info.persistent_id,
        title: info.title,
        url: info.url,
        active,
        role: kind,
        pin: claim.map(|claim| claim.pin),
        pin_side: claim.map(|claim| claim.side),
        behind,
        pinned: now.pinned,
        expects_pinned: roles::expects_pinned(role),
        session_excluded: now.session_excluded,
        loading: now.loading,
        discarded: now.discarded,
        unloaded: now.unloaded,
        crashed: now.crash != TabCrash::None,
        audible: now.alerts.contains(TabAlerts::AUDIBLE),
        muted: now.muted,
        dev_tools: now.devtools != DevTools::Closed,
        ignores_input: now.ignores_input,
        group: now.group.map(|group| group.to_string()),
        split: now.split.map(|split| split.to_string()),
        opened_by: now.opened_by.map(BrowserTab::id),
        last_active: now.last_active_ms,
    })
}
