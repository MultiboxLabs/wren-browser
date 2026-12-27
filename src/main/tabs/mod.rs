// What the app does to a Browser's tabs, whether the page, the main menu or
// a context menu asks.
//
// What each tab is, a tab of the sidebar's list, a pin's, a peek or the
// placeholder, is its role (roles.rs). The list shows the tabs whose role is
// to be listed. So every index the list, its moves and its menu use is
// among those (`listed`), and is turned into the Browser's own only where a
// tab is put in place (`at_list`).
//
// Tabs brought from another Browser move there if it is of their profile,
// and close and are made again if it is of another (recreate.rs).
//
// A tab ignores input while any lock is on it, such as one a window's
// dialog holds on all its tabs (input.rs).

pub mod archive;
pub mod auto_pip;
pub mod back;
pub mod closes;
pub mod divider;
pub mod groups;
pub mod history;
pub mod input;
pub mod placeholder;
pub mod previews;
mod recreate;
pub mod roles;
pub mod rows;
pub mod top_colour;

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use std::rc::Rc;

use wren::{
    Browser, BrowserTab, BrowserType, Change, ChangeKind, Error, MainThread, SplitLayout,
    TabFields, TabGroup, TabSplit, TabState,
};

use crate::analytics::{Crash, Event, TabFrom};
use crate::app::{State, strings};
use crate::clipboard;
use crate::db::Db;
use crate::ipc;
use crate::peeks;
use crate::pins;
use crate::popovers::toasts::{self, OwnToast};
use crate::sidebar::items;
use crate::windows::{self, Place};

/// What `tabs/` keeps between calls: tab roles, placeholder tabs, divider drag
/// state, preview capture tracking, input locks, pending close counts and the
/// videos put in Picture in Picture, and the tabs' rows.
#[derive(Default)]
pub struct Tabs {
    pub(crate) roles: roles::Roles,
    pub(crate) rows: rows::Rows,
    pub(crate) placeholder: placeholder::Placeholder,
    pub(crate) divider: divider::Divider,
    pub(crate) previews: previews::Previews,
    pub(crate) input: input::Input,
    pub(crate) closes: closes::Closes,
    pub(crate) auto_pip: auto_pip::AutoPip,
}

impl Tabs {
    pub fn new(db: &Db) -> Tabs {
        Tabs {
            rows: rows::Rows::new(db),
            ..Tabs::default()
        }
    }
}

/// What follows a change to `browser`'s tabs, to one of them, or to a split
/// (`change`). What was kept of the tabs that closed is forgotten, and a tab
/// that a page opened joins that page's row (rows.rs). A placeholder goes, or
/// stays, as the tabs change, and the pins' links follow them, then the peeks
/// in front of the pins' tabs. A tab left for another has its picture taken,
/// and one whose page changes has it go stale. The page is told of the tabs
/// when a pin or a peek settled. Tabs that come to a Browser take on its
/// window's locks on their input.
pub fn changed(state: &Rc<State>, browser: &Browser, change: &Change) {
    // A step of a divider's drag changes nothing but its ratio.
    if change.kind == ChangeKind::Split
        && change
            .split
            .is_some_and(|split| divider::is_dragged(state, split))
    {
        return;
    }
    // Only a change to the list closes a tab. One tab's change comes often,
    // as a page loads or the pointer goes over its links, and each of these
    // asks Chromium of every tab it has kept.
    if change.kind == ChangeKind::Tabs {
        closes::settle(state);
        roles::forget_closed(state);
        input::forget_closed(state);
        auto_pip::forget_closed(state);
        items::carry::forget_gone(state);
        rows::follow(state, browser);
    }
    auto_pip::follow(state, change);
    placeholder::settle(state, browser);
    previews::follow_active(state, browser);
    if let Some(tab) = change.tab
        && change
            .tab_fields
            .intersects(TabFields::URL | TabFields::LOADING)
    {
        previews::page_changed(state, tab);
    }
    // A peek depends on the role of the tab behind it, which the pins
    // settle first.
    let pins_changed = pins::settle(state, browser, change);
    let peeks_changed = peeks::settle(state, browser, change);
    if (pins_changed || peeks_changed)
        && let Some(window) = state.windows.of(browser)
    {
        ipc::send_tabs(state, &window, browser);
    }
    if change.kind == ChangeKind::Tabs
        && let Some(window) = state.windows.of(browser)
    {
        input::follow(state, &window, browser);
    }
}

/// Counts a tab whose page has just crashed, if `change` says one did.
pub fn record_crash(state: &State, change: &Change) {
    if change.kind != ChangeKind::Tab || !change.tab_fields.contains(TabFields::CRASHED) {
        return;
    }
    let crash = change
        .tab
        .and_then(|tab| tab.state().ok())
        .map(|tab| tab.crash);
    if let Some(reason) = crash.and_then(Crash::of) {
        state.analytics.record(Event::TabCrashed { reason });
    }
}

/// When `tab` was last in use: what archiving counts from, and a pin's last
/// use (pins/). Now while it is shown or its Browser's active tab, even in a
/// window not on screen; Chromium keeps it across launches, so a tab left a
/// long while ago counts from then.
pub fn last_active(tab: BrowserTab) -> SystemTime {
    tab.state()
        .map_or_else(|_| SystemTime::now(), |state| last_active_in(&state))
}

/// `last_active`, from a tab's state already read.
pub fn last_active_in(state: &TabState) -> SystemTime {
    last_active_from_ms(state.last_active_ms)
}

fn last_active_from_ms(last_active_ms: i64) -> SystemTime {
    u64::try_from(last_active_ms)
        .ok()
        .filter(|ms| *ms > 0)
        .map_or_else(SystemTime::now, |ms| UNIX_EPOCH + Duration::from_millis(ms))
}

/// The Browser's tabs, in order, as handles alone (without copying their
/// state or strings).
pub fn all(browser: &Browser) -> Vec<BrowserTab> {
    (0..browser.tab_count())
        .filter_map(|index| browser.tab_at(index))
        .collect()
}

/// The tab of `browser` used last before `tab`, of those the window shows as
/// tabs (of the list or a pin's, not a peek or the placeholder): what a
/// drag of `tab` over the page goes back to, to split with (split-drop.tsx
/// in the page). None if `tab` is the only one. By Chromium's own time, not
/// `last_active`'s: one it has none for is the oldest here, not in use now.
pub fn used_before(state: &State, browser: &Browser, tab: BrowserTab) -> Option<BrowserTab> {
    all(browser)
        .into_iter()
        .filter(|each| {
            *each != tab
                && (roles::is_listed(state, *each) || roles::pin_of(state, *each).is_some())
        })
        .max_by_key(|each| each.state().map_or(0, |state| state.last_active_ms))
}

/// A tab on `url`, at the top of the list, as the sidebar shows new tabs.
/// `from` says who asked, where a person did, and is counted.
pub fn open(
    state: &State,
    browser: &Browser,
    url: &str,
    from: Option<TabFrom>,
) -> Result<(), Error> {
    browser
        .add_tab(url, Some(at_list(state, browser, 0)), true)
        .map(drop)?;
    if let Some(from) = from {
        state.analytics.record(Event::TabOpened { from });
    }
    Ok(())
}

/// Where a new tab goes: its index in the list, its group there (None: none),
/// and the tab whose row it joins (None: a row of its own, rows.rs).
#[derive(Clone, Copy)]
pub struct NewPlace {
    index: usize,
    group: Option<TabGroup>,
    beside: Option<BrowserTab>,
}

impl NewPlace {
    /// Before every other tab, in a row of its own.
    pub const TOP: NewPlace = NewPlace {
        index: 0,
        group: None,
        beside: None,
    };
}

/// Where a tab the user opens goes: the top of the list, or in a window whose
/// pages are in rows (Layout Mode), after the active tab, in its row. A peek is
/// in the row of the tab behind it.
pub fn place_of_new(state: &State, browser: &Browser) -> NewPlace {
    let beside = browser
        .active_tab()
        .filter(|_| windows::layout(state).rows)
        .and_then(|active| match roles::of(state, active) {
            roles::Role::Listed | roles::Role::Pin(_) => Some(active),
            roles::Role::Peek { behind, .. } => Some(behind),
            roles::Role::Placeholder | roles::Role::Leaving => None,
        });
    let Some(beside) = beside else {
        return NewPlace::TOP;
    };
    // A pin's tab is before the list's, which it is none of.
    let row = with_split(beside);
    let last = listed(state, browser)
        .iter()
        .rposition(|tab| row.contains(tab));
    NewPlace {
        index: last.map_or(0, |last| last + 1),
        group: last.and_then(|_| beside.state().ok()?.group),
        beside: Some(beside),
    }
}

/// Opens a tab on `url` at `place`, shown if `activate`.
pub fn open_new(
    state: &State,
    mt: MainThread,
    browser: &Browser,
    url: &str,
    place: NewPlace,
    activate: bool,
) -> Result<(), Error> {
    let NewPlace {
        index,
        group,
        beside,
    } = place;
    let tab = add_at(state, mt, browser, url, index, group, activate)?;
    rows::place(state, tab, beside);
    Ok(())
}

/// Opens a tab at `place` with `open`, which is given the Browser's index for
/// it and answers with the tab, if one opened. A popup's new tab opens in
/// another Browser, which `place` says nothing of, so it stays where Chromium
/// puts it.
pub fn open_new_with(
    state: &State,
    mt: MainThread,
    browser: &Browser,
    place: NewPlace,
    open: impl FnOnce(usize) -> Result<Option<BrowserTab>, Error>,
) -> Result<(), Error> {
    let opened = open(at_list(state, browser, place.index))?;
    let Some(tab) = opened.filter(|tab| tab.browser().as_ref() == Some(browser)) else {
        return Ok(());
    };
    rows::place(state, tab, place.beside);
    // It opened in its place. Only its group can differ, as an index names none.
    if tab.state()?.group == place.group {
        return Ok(());
    }
    move_tab(state, mt, browser, tab, place.index, place.group)
}

/// The tabs the sidebar's list shows, in its order: those whose role is to
/// be listed (roles.rs), which a pin's tab and the placeholder are not.
pub fn listed(state: &State, browser: &Browser) -> Vec<BrowserTab> {
    all(browser)
        .into_iter()
        .filter(|tab| roles::is_listed(state, *tab))
        .collect()
}

/// The split `tab` is in, if any.
pub fn split_of(tab: BrowserTab) -> Option<TabSplit> {
    tab.state().ok()?.split
}

/// `tab`, and the other of its split if it is in one, in their order: the
/// tabs of its row.
pub fn with_split(tab: BrowserTab) -> Vec<BrowserTab> {
    split_of(tab)
        .and_then(|split| in_split(split).ok())
        .unwrap_or_else(|| vec![tab])
}

/// Copies `tab`'s row after it, in the background: the tab, or both tabs of
/// its split, joined in a split of their own with its layout and ratio. The
/// copy is in the same row (rows.rs).
pub fn duplicate(state: &State, tab: BrowserTab) -> Result<(), Error> {
    let copy_of = |original: BrowserTab| {
        let copy = original.duplicate(false)?;
        rows::place(state, copy, Some(original));
        Ok(copy)
    };
    let Some(split) = split_of(tab) else {
        return copy_of(tab).map(drop);
    };
    let halves = split.state()?;
    let (Some(first), Some(second)) = (halves.first, halves.second) else {
        return Err(Error::TabUnavailable);
    };
    // Chromium puts the copy of a split's first tab between its two, and
    // ends the split, but the copy of its second tab after it. So the
    // second is copied, then the first as the second, with the sides
    // swapped while it is, which leaves the copies in order after the split.
    let second_copy = copy_of(second)?;
    split.swap_tabs()?;
    let first_copy = copy_of(first);
    split.swap_tabs()?;
    let copy = first_copy?.split_with(second_copy, halves.layout)?;
    copy.set_ratio(halves.ratio, false)
}

/// Whether closing `tab` may show its page's "Leave site?" prompt, where the
/// user can keep the tab. Otherwise a tab asked to close does close.
pub fn may_ask_before_close(tab: BrowserTab) -> bool {
    tab.state().is_ok_and(|state| state.may_ask_before_close)
}

// The Browser's index of `index` among the listed tabs: where the listed
// tab there is now, or past the last of them. With none listed, it is past
// the tabs Chromium has pinned, which it keeps first.
fn at_list(state: &State, browser: &Browser, index: usize) -> usize {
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

/// Whether `url` is Chromium's New Tab page, or none yet.
pub fn is_new_tab(url: &str) -> bool {
    url.is_empty() || url.starts_with("chrome://newtab")
}

/// Closes `tabs`, and the peek in front of each (`with_peeks`). When they
/// are all the Browser has, a placeholder stands in for them, and the
/// Browser stays (`placeholder`).
pub fn close(state: &State, browser: &Browser, tabs: &[BrowserTab]) -> Result<(), Error> {
    let tabs = with_peeks(state, tabs);
    placeholder::stand_in(state, browser, &tabs)?;
    for tab in tabs {
        tab.close()?;
    }
    Ok(())
}

/// `tabs`, then the peek in front of each that has one (roles.rs): what
/// closes when the person closes `tabs`, as a peek has no row of its own to
/// be closed from. A peek whose tab behind closes some other way, such as
/// its page closing itself, becomes a tab of the list instead (peeks/).
pub fn with_peeks(state: &State, tabs: &[BrowserTab]) -> Vec<BrowserTab> {
    let peeks = tabs.iter().filter_map(|tab| roles::peek_of(state, *tab));
    tabs.iter().copied().chain(peeks).collect()
}

/// Clears the list: closes its tabs but the active one, or the active one
/// when it is the only one. The placeholder stays, and so do the pins'
/// tabs, as neither is the list's.
pub fn clear(state: &State, browser: &Browser) -> Result<(), Error> {
    let active = browser.active_tab();
    let tabs = listed(state, browser);
    let others: Vec<_> = tabs
        .iter()
        .copied()
        .filter(|tab| Some(*tab) != active)
        .collect();
    close(
        state,
        browser,
        if others.is_empty() { &tabs } else { &others },
    )
}

/// What keeps tabs together in the sidebar's list: a group's, or a split's.
#[derive(Clone, Copy, PartialEq)]
enum Together {
    Group(TabGroup),
    Split(TabSplit),
}

/// The runs of tabs a tab moves among, as the sidebar draws them, and which
/// is the tab's: the tabs of a group together, then a split's two together,
/// and each other tab alone. A tab in a group moves among that group's.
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
/// (1), as Move Tab Up and Move Tab Down do: a pin's moves its pin among the
/// pins beside it (`pins::move_by`), and any other moves in the list.
pub fn move_by(
    state: &State,
    mt: MainThread,
    place: &Place,
    browser: &Browser,
    tab: BrowserTab,
    by: isize,
) -> Result<(), String> {
    match roles::pin_of(state, tab) {
        Some(pin) => pins::move_by(state, place, pin, by),
        None => move_in_list(state, mt, browser, tab, by).map_err(|error| format!("{error:?}")),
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

/// Whether an address from outside Wren may open: one dropped on the
/// sidebar, or sent by another app or a launch (`windows::open_urls`). Only
/// a web address or a file's is let through.
pub fn opens_from_outside(url: &str) -> bool {
    ["https://", "http://", "file://"]
        .iter()
        .any(|scheme| url.starts_with(scheme))
}

/// A tab on `url`, shown, at `index` of the list and in `group` (None:
/// none). The page puts what is dropped on it here (`opens_from_outside`).
pub fn open_at(
    state: &State,
    mt: MainThread,
    browser: &Browser,
    url: &str,
    index: usize,
    group: Option<TabGroup>,
) -> Result<(), Error> {
    if !opens_from_outside(url) {
        return Err(Error::InvalidArgument);
    }
    add_at(state, mt, browser, url, index, group, true).map(drop)
}

/// A tab on `url` at `index` of the list and in `group` (None: none),
/// shown if `activate`.
pub fn add_at(
    state: &State,
    mt: MainThread,
    browser: &Browser,
    url: &str,
    index: usize,
    group: Option<TabGroup>,
    activate: bool,
) -> Result<BrowserTab, Error> {
    let tab = browser.add_tab(url, Some(at_list(state, browser, index)), activate)?;
    move_tab(state, mt, browser, tab, index, group)?;
    Ok(tab)
}

/// Which half of a split a tab takes, and how the split lays out its two.
#[derive(Clone, Copy, Debug)]
pub struct SplitHalf {
    /// 0 the first, at the left or the top; 1 the second.
    pub index: usize,
    pub layout: SplitLayout,
}

impl SplitHalf {
    /// `taking`, which takes this half, and `other`, in the split's order.
    pub fn order<T>(self, taking: T, other: T) -> (T, T) {
        if self.index == 0 {
            (taking, other)
        } else {
            (other, taking)
        }
    }
}

/// Shows `first` and `second` in a split of their own, side by side or
/// stacked, as `layout` says, `first` at the left or top. Chromium puts them
/// next to each other, in `first`'s group.
pub fn split(first: BrowserTab, second: BrowserTab, layout: SplitLayout) -> Result<(), Error> {
    first.split_with(second, layout).map(drop)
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

/// The tabs of `split`, in their order.
pub fn in_split(split: TabSplit) -> Result<Vec<BrowserTab>, Error> {
    let state = split.state()?;
    Ok([state.first, state.second].into_iter().flatten().collect())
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

/// Puts `tabs` in a new group, which is named "Group 1", "Group 2" and so on
/// and takes the colour the Browser's groups use least, so it is never left
/// untitled and grey.
pub fn new_group(
    mt: MainThread,
    browser: &Browser,
    tabs: &[BrowserTab],
) -> Result<TabGroup, Error> {
    let groups = browser.tabs().map(|tabs| tabs.groups).unwrap_or_default();
    let used: Vec<_> = groups.iter().map(|group| group.color).collect();
    let titles: Vec<_> = groups.into_iter().map(|group| group.title).collect();
    let number = next_group_number(&titles);
    let group = BrowserTab::group(mt, tabs)?;
    group.set_visuals(
        &strings::sidebar::groups::numbered(number),
        groups::least_used_color(&used),
        false,
    )?;
    Ok(group)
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

/// Puts the active tab's address on the clipboard, and says so in a toast.
/// Chromium's New Tab page has none to copy (as `isNewTab` in
/// pages/ui/address.ts).
pub fn copy_url(browser: &Browser) -> Result<(), Error> {
    let Some(tab) = browser.active_tab() else {
        return Ok(());
    };
    let url = tab.url();
    if is_new_tab(&url) {
        return Ok(());
    }
    copy_link(browser, tab)?;
    toasts::show(browser, OwnToast::UrlCopied)
}

/// Puts the address of `tab`, one of `browser`'s, on the clipboard, with
/// its title.
pub fn copy_link(browser: &Browser, tab: BrowserTab) -> Result<(), Error> {
    let off_the_record = clipboard::is_off_the_record(browser);
    clipboard::copy_link(&tab.url(), Some(tab.title()), off_the_record)
}

/// The group an ID from a page names, if it is `browser`'s.
pub fn group(mt: MainThread, browser: &Browser, id: &str) -> Option<TabGroup> {
    TabGroup::parse(mt, id).filter(|group| group.browser().as_ref() == Some(browser))
}

/// The tabs of `group`, in their order.
pub fn in_group(browser: &Browser, group: TabGroup) -> Vec<BrowserTab> {
    all(browser)
        .into_iter()
        .filter(|tab| tab.state().is_ok_and(|state| state.group == Some(group)))
        .collect()
}

fn next_group_number(titles: &[String]) -> usize {
    (1..)
        .find(|number| !titles.contains(&strings::sidebar::groups::numbered(number)))
        .unwrap_or(1)
}

fn failed(error: Error) -> String {
    format!("{error:?}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_web_and_file_urls_open_from_outside() {
        assert!(opens_from_outside("https://wrenbrowser.com"));
        assert!(opens_from_outside("http://localhost:3000/test"));
        assert!(opens_from_outside("file:///Users/test/doc.pdf"));
        assert!(!opens_from_outside("chrome://settings"));
        assert!(!opens_from_outside("wren://migrate"));
        assert!(!opens_from_outside("javascript:alert(1)"));
        assert!(!opens_from_outside("data:text/html,hi"));
        assert!(!opens_from_outside("mailto:hello@example.com"));
        assert!(!opens_from_outside(""));
    }

    #[test]
    fn is_new_tab_matches_empty_and_newtab_prefix() {
        assert!(is_new_tab(""));
        assert!(is_new_tab("chrome://newtab"));
        assert!(is_new_tab("chrome://newtab/"));
        assert!(!is_new_tab("chrome://settings"));
        assert!(!is_new_tab("https://example.com"));
    }

    #[test]
    fn split_half_orders_taking_and_other() {
        let first = SplitHalf {
            index: 0,
            layout: SplitLayout::SideBySide,
        };
        let second = SplitHalf {
            index: 1,
            layout: SplitLayout::Stacked,
        };
        assert_eq!(first.order("new", "existing"), ("new", "existing"));
        assert_eq!(second.order("new", "existing"), ("existing", "new"));
    }

    #[test]
    fn last_active_from_ms_converts_positive_epoch_and_falls_back_on_non_positive() {
        assert_eq!(
            last_active_from_ms(1_700_000_000_000),
            UNIX_EPOCH + Duration::from_millis(1_700_000_000_000)
        );
        let before = SystemTime::now();
        let zero = last_active_from_ms(0);
        let negative = last_active_from_ms(-50);
        let after = SystemTime::now();
        assert!(zero >= before && zero <= after);
        assert!(negative >= before && negative <= after);
    }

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

    #[test]
    fn next_group_number_picks_lowest_unused_positive_number() {
        assert_eq!(next_group_number(&[]), 1);
        assert_eq!(next_group_number(&["Work".into()]), 1);
        let one = strings::sidebar::groups::numbered(1);
        let three = strings::sidebar::groups::numbered(3);
        assert_eq!(next_group_number(std::slice::from_ref(&one)), 2);
        assert_eq!(next_group_number(&[one, three]), 2);
    }
}
