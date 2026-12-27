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
pub mod list;
pub mod media;
pub mod placeholder;
pub mod previews;
mod recreate;
pub mod roles;
pub mod rows;
pub mod top_colour;

pub use closes::{clear, may_ask_before_close, with_peeks};
pub use groups::{group, in_group, new_group};
use list::at_list;
pub use list::{
    bring_in, crosses_profile, listed, move_by, move_group, move_here, move_split, move_tab,
};

use std::rc::Rc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use wren::{
    Browser, BrowserTab, Change, ChangeKind, Error, MainThread, SplitLayout, TabFields, TabGroup,
    TabSplit, TabState,
};

use crate::app::State;
use crate::db::Db;
use crate::features::analytics::{Crash, Event, TabFrom};
use crate::features::clipboard;
use crate::features::peeks;
use crate::features::pins;
use crate::features::popovers::toasts::{self, OwnToast};
use crate::features::sidebar::items;
use crate::features::windows;
use crate::ipc;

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

/// The tabs of `split`, in their order.
pub fn in_split(split: TabSplit) -> Result<Vec<BrowserTab>, Error> {
    let state = split.state()?;
    Ok([state.first, state.second].into_iter().flatten().collect())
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

/// Whether `url` is Chromium's New Tab page, or none yet.
pub fn is_new_tab(url: &str) -> bool {
    url.is_empty() || url.starts_with("chrome://newtab")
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

/// Activates `tab`, or the peek covering `tab` (or its split partner) so a
/// backing tab never flickers active in front of its peek.
pub fn activate(state: &State, tab: BrowserTab) -> Result<(), Error> {
    let target = with_split(tab)
        .into_iter()
        .find_map(|each| roles::peek_of(state, each))
        .unwrap_or(tab);
    target.activate()
}

/// Sets whether `tab`'s audio is muted.
pub fn set_muted(tab: BrowserTab, muted: bool) -> Result<(), Error> {
    tab.set_muted(muted)
}

/// Shows `first` and `second` in a split of their own, side by side or
/// stacked, as `layout` says, `first` at the left or top. Chromium puts them
/// next to each other, in `first`'s group.
pub fn split(first: BrowserTab, second: BrowserTab, layout: SplitLayout) -> Result<(), Error> {
    first.split_with(second, layout).map(drop)
}

/// Splits `browser`'s active tab with `tab`, if the Browser has an active tab.
pub fn split_with_active(
    browser: &Browser,
    tab: BrowserTab,
    layout: SplitLayout,
) -> Result<(), Error> {
    match browser.active_tab() {
        Some(active) => split(active, tab, layout),
        None => Ok(()),
    }
}

/// Unsplits `tab`'s split, if it is in one.
pub fn unsplit(tab: BrowserTab) -> Result<(), Error> {
    split_of(tab).map_or(Ok(()), |split| split.unsplit())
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
}
