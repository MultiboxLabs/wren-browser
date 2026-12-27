// What a drop in the sidebar does. Everything the sidebar draws is an item: a
// tab of the list (or its split), a group, or a pin (pins/), which is a
// pinned tab, a favourite or a folder. The page says which item goes where
// (ipc/items.rs), and this decides what that means: a move in the list, into
// a group or out of one, pinning, unpinning, a move among the pins, a
// split, or a group kept as a folder. It is the one place that knows which
// item may go where, and calls tabs/ and pins/ for each.
//
// An item of the list that is in another of the window's spaces, or in
// another window, moves to the destination's Browser first
// (windows/move_tabs.rs), then lands as one of its own would. In a space of
// another profile it is made again, and what lands is the new one. A drop
// from another window names its tabs and groups by their tokens (carry.rs).
//
// Several tabs of the list that are marked move together, or several
// pinned tabs (together.rs), each as it would alone, one after another.
//
// What an item's menu does is in menu.rs. Keeping a tab from there is a
// move here.

pub mod carry;
mod crossing;
pub mod menu;
mod together;

pub(crate) use crossing::Asking;
pub use crossing::{
    Crossing, answer_crossing, ask_before_crossing, forget_crossing, page_crossing,
};

use std::collections::HashMap;
use std::rc::Rc;

use serde::Deserialize;
use ts_rs::TS;
use wren::{Browser, BrowserTab, MainThread, SplitLayout, TabGroup};

use crate::app::State;
use crate::db::{PinId, PinPage, SpaceId};
use crate::features::analytics::{self, Event, SplitFrom, TabFrom};
use crate::features::pins::{self, PinTarget};
use crate::features::tabs::{self, SplitHalf};
use crate::features::windows::{self, Place, WindowId};

/// An item, as the page names it: a tab of the list, which stands for its
/// split if it is in one; a group, by its ID, which Chromium keeps as the
/// group moves, to another Browser too; or a pin.
#[derive(Clone, Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum ItemRef {
    Tab(i32),
    Group(String),
    Pin(PinId),
}

// An item of the list, found: a tab, which stands for its split if it is in
// one, or a group.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Listed {
    Tab(BrowserTab),
    Group(TabGroup),
}

impl Listed {
    // The Browser it is in; none once it has gone.
    fn browser(self) -> Option<Browser> {
        match self {
            Listed::Tab(tab) => tab.browser(),
            Listed::Group(group) => group.browser(),
        }
    }

    // As the page names it.
    fn item(self) -> ItemRef {
        match self {
            Listed::Tab(tab) => ItemRef::Tab(tab.id()),
            Listed::Group(group) => ItemRef::Group(group.to_string()),
        }
    }
}

/// Where an item goes: a place in the sidebar of `space`, or of the window's
/// own place if it names none, as a window on a profile does.
#[derive(Clone, Debug, Deserialize, TS)]
pub struct Destination {
    pub space: Option<SpaceId>,
    #[serde(flatten)]
    pub target: Target,
}

/// A place in a sidebar.
#[derive(Clone, Debug, Deserialize, TS)]
#[serde(tag = "to", rename_all = "camelCase")]
#[ts(rename = "ItemPlace")]
pub enum Target {
    /// Among the favourites, at `index` (None: last).
    Favorites { index: Option<usize> },
    /// Among the space's pins, at the top or in `folder`, at `index` there
    /// (None: last).
    Pinned {
        folder: Option<PinId>,
        index: Option<usize>,
    },
    /// In the list, its first tab at `index` among the list's tabs
    /// (`tabs::listed`), in the group of the ID `group`, or in none.
    Tabs { group: Option<String>, index: usize },
    /// On `side` of another tab, to make a split with it: of its row, or
    /// of its page.
    Split { with: ItemRef, side: Side },
}

/// The side of another tab a tab is dropped on: a half of its row, or an
/// edge of its page, which a split can stack it above or below.
#[derive(Clone, Copy, Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "SplitSide")]
pub enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

impl Side {
    // The half of the split it makes that the tab dropped on it takes.
    fn half(self) -> SplitHalf {
        let (index, layout) = match self {
            Side::Left => (0, SplitLayout::SideBySide),
            Side::Right => (1, SplitLayout::SideBySide),
            Side::Top => (0, SplitLayout::Stacked),
            Side::Bottom => (1, SplitLayout::Stacked),
        };
        SplitHalf { index, layout }
    }
}

/// What a move did, for what counts it (analytics/).
pub enum Moved {
    /// It changed place where it was kept: in the list, or among the pins.
    Placed,
    /// A tab of the list became a pin.
    Pinned(PinTarget),
    /// A pin became a tab of the list.
    Unpinned,
    /// Two tabs became a split, one of them a pin's if `pin`.
    Split { pin: bool },
    /// A group became a folder of the pins.
    Folder,
}

const NO_PLACE_FOR_GROUP: &str = "A group goes only to the list or the pins.";

/// What a dropped address became.
pub enum Added {
    Tab,
    Pin,
}

/// Moves `item` to `to` in window `window`, then calls `done` with what
/// that did, or why it did not move. A space without a Browser gets one
/// first, so `done` may be called later.
pub fn move_item(
    state: &Rc<State>,
    mt: MainThread,
    window: WindowId,
    item: ItemRef,
    to: Destination,
    done: impl FnOnce(Result<Moved, String>) + 'static,
) {
    let place = match place_of(state, window, to.space) {
        Ok(place) => place,
        Err(error) => return done(Err(error)),
    };
    match item {
        ItemRef::Pin(id) => move_pin(state, mt, window, place, id, to.target, done),
        ItemRef::Tab(_) | ItemRef::Group(_) => {
            move_listed(state, mt, window, place, item, to.target, done)
        }
    }
}

/// Moves what a page names to `to` in window `window`, as `move_items` does,
/// once the user agrees, if it makes tabs again in another profile. The items
/// are found before it asks, as a drag's tokens name nothing once it is over.
pub fn ask_and_move(
    state: &Rc<State>,
    mt: MainThread,
    window: WindowId,
    items: Vec<carry::Moving>,
    to: Destination,
    done: impl FnOnce(Result<(), String>) + 'static,
) {
    let found = items
        .into_iter()
        .map(|item| item.item(state))
        .collect::<Result<Vec<_>, _>>()
        .and_then(|items| {
            let crossing = crossing::crossing(state, mt, window, &items, &to)?;
            Ok((items, crossing))
        });
    let (items, crossing) = match found {
        Ok(found) => found,
        Err(error) => return done(Err(error)),
    };
    let mover = state.clone();
    ask_before_crossing(state, window, crossing, move |go| {
        if go {
            move_items(&mover, mt, window, items, to, done);
        } else {
            done(Err("The move was cancelled.".into()));
        }
    });
}

/// Moves `items` to `to` in window `window`, counts what each move did, then
/// calls `done`, with why they did not move if they did not. One item moves
/// as `move_item` moves it. Several, which are all tabs of the list or all
/// pinned tabs, land together from the place `to` names, in the order they
/// are given: where one of them may not go, none go.
pub fn move_items(
    state: &Rc<State>,
    mt: MainThread,
    window: WindowId,
    mut items: Vec<ItemRef>,
    to: Destination,
    done: impl FnOnce(Result<(), String>) + 'static,
) {
    let counted = state.clone();
    let done = move |moved: Result<Vec<Moved>, String>| {
        done(moved.map(|moved| count_moves(&counted, moved)));
    };
    if items.len() != 1 {
        return together::move_together(state, mt, window, items, to, Box::new(done));
    }
    let Some(item) = items.pop() else { return };
    move_item(state, mt, window, item, to, |moved| {
        done(moved.map(|moved| vec![moved]));
    });
}

/// Puts an address dropped on the sidebar at `to`: a tab on it in the list,
/// shown, or an unopened pin among the pins or the favourites. Counts
/// which, then calls `done`, as `move_items` does.
pub fn add_address(
    state: &Rc<State>,
    mt: MainThread,
    window: WindowId,
    url: String,
    to: Destination,
    done: impl FnOnce(Result<(), String>) + 'static,
) {
    let counted = state.clone();
    let done = move |added: Result<Added, String>| {
        done(added.map(|added| count_add(&counted, added)));
    };
    let place = match place_of(state, window, to.space) {
        Ok(place) => place,
        Err(error) => return done(Err(error)),
    };
    let pin =
        |target, index| pins::add_address(state, &place, &url, target, index).map(|_| Added::Pin);
    match to.target {
        Target::Favorites { index } => done(pin(PinTarget::Favorites, index)),
        Target::Pinned { folder, index } => done(pin(PinTarget::Space { parent: folder }, index)),
        Target::Tabs { group, index } => {
            let inner = state.clone();
            windows::with_browser_of(state, mt, window, place, move |browser| {
                done(browser.and_then(|browser| {
                    let group = group_of(mt, &browser, group.as_deref())?;
                    tabs::open_at(&inner, mt, &browser, &url, index, group)
                        .map_err(|error| error.to_string())?;
                    Ok(Added::Tab)
                }));
            })
        }
        Target::Split { .. } => done(Err("An address makes no split.".into())),
    }
}

// A pin goes among the pins or the favourites as it is, and to the list as
// an ordinary tab, from any space of any profile. The database refuses a
// folder in the favourites. A tab pin dropped on half of a tab of the list
// goes to the list too, in a split with that tab, and one dropped on half
// of another tab pin's row goes into that pin, as its split's other side. A
// pin of another space comes to this one's pins first, for the list
// (pins/). One that goes to another profile brings the window to the space
// it went to, as tabs do.
fn move_pin(
    state: &Rc<State>,
    mt: MainThread,
    window: WindowId,
    place: Place,
    id: PinId,
    target: Target,
    done: impl FnOnce(Result<Moved, String>) + 'static,
) {
    let crosses = match pins::goes_to_another_profile(state, &place, id) {
        Ok(crosses) => crosses,
        Err(error) => return done(Err(error)),
    };
    let done = {
        let (state, place) = (state.clone(), place.clone());
        move |moved: Result<Moved, String>| {
            if crosses && moved.is_ok() {
                windows::show_brought(&state, window, &place);
            }
            done(moved);
        }
    };
    let among =
        |target, index| pins::move_pin(state, &place, id, target, index).map(|()| Moved::Placed);
    match target {
        Target::Favorites { index } => done(among(PinTarget::Favorites, index)),
        Target::Pinned { folder, index } => done(among(PinTarget::Space { parent: folder }, index)),
        Target::Tabs { group, index } => {
            let (inner, to) = (state.clone(), place.clone());
            windows::with_browser_of(state, mt, window, place, move |browser| {
                done(browser.and_then(|browser| {
                    let group = group_of(mt, &browser, group.as_deref())?;
                    pins::to_list(&inner, mt, &browser, &to, id, index, group)?;
                    Ok(Moved::Unpinned)
                }));
            });
        }
        Target::Split {
            with: ItemRef::Tab(with),
            side,
        } => done((|| {
            let found = state.windows.get(window).ok_or("The window is closing.")?;
            let browser = found.browser_of(&place).ok_or("There is no such tab.")?;
            let tab = tab_of(mt, &browser, with)?;
            pins::split_in_list(state, mt, &browser, &place, id, tab, side.half())?;
            Ok(Moved::Split { pin: true })
        })()),
        Target::Split {
            with: ItemRef::Pin(with),
            side,
        } => {
            let (inner, to) = (state.clone(), place.clone());
            windows::with_browser_of(state, mt, window, place, move |browser| {
                done(browser.and_then(|browser| {
                    pins::split_pins(&inner, mt, &browser, &to, id, with, side.half())?;
                    Ok(Moved::Split { pin: true })
                }));
            });
        }
        Target::Split { .. } => done(Err("A pin makes no split with a group.".into())),
    }
}

// A tab of the list, its split or a group, of any window: it lands in its
// own Browser at once, or moves to the destination's first.
fn move_listed(
    state: &Rc<State>,
    mt: MainThread,
    window: WindowId,
    place: Place,
    item: ItemRef,
    target: Target,
    done: impl FnOnce(Result<Moved, String>) + 'static,
) {
    let found = (|| {
        let found = state.windows.get(window).ok_or("The window is closing.")?;
        let (listed, source) = listed(mt, &item)?;
        if state.windows.of(&source).is_none() {
            return Err("There is no such item.".to_owned());
        }
        let moving = moving(&source, listed)?;
        let there = found.browser_of(&place);
        may_land(
            state,
            mt,
            &place,
            there.as_ref(),
            listed,
            moving.len(),
            &target,
        )?;
        let captured =
            if there.as_ref() != Some(&source) && windows::remakes_for(state, &source, &place)? {
                moving.iter().map(|tab| pins::page_of(*tab)).collect()
            } else {
                Vec::new()
            };
        Ok((listed, source, moving, there, captured))
    })();
    let (listed, source, moving, there, captured_pages) = match found {
        Ok(found) => found,
        Err(error) => return done(Err(error)),
    };
    if there.as_ref() == Some(&source) {
        return done(land(
            state,
            mt,
            &source,
            &place,
            listed,
            target,
            &HashMap::new(),
        ));
    }
    // Where it is dropped in the list, or beside the tab it splits with;
    // what is pinned goes to the top first.
    let index = match target {
        Target::Tabs { index, .. } => index,
        Target::Split {
            with: ItemRef::Tab(with),
            ..
        } => there
            .and_then(|browser| {
                let listed = tabs::listed(state, &browser);
                listed.iter().position(|each| each.id() == with)
            })
            .unwrap_or(0),
        _ => 0,
    };
    let inner = state.clone();
    let carried = moving.clone();
    windows::move_to_place(
        state,
        mt,
        window,
        moving,
        place.clone(),
        index,
        move |moved| {
            done(moved.and_then(|(browser, brought)| {
                let captured: HashMap<BrowserTab, PinPage> =
                    brought.iter().copied().zip(captured_pages).collect();
                let listed = brought_as(listed, &carried, &brought)?;
                land(&inner, mt, &browser, &place, listed, target, &captured)
            }));
        },
    );
}

// `item` as it is once its tabs, `moving`, have come to another Browser as
// `brought`, in the same order: the same tab and group when they moved
// within their profile, or those made for them in another.
fn brought_as(
    item: Listed,
    moving: &[BrowserTab],
    brought: &[BrowserTab],
) -> Result<Listed, String> {
    let gone = || "The item has gone.".to_owned();
    match item {
        Listed::Tab(tab) => {
            let index = moving
                .iter()
                .position(|each| *each == tab)
                .ok_or_else(gone)?;
            brought
                .get(index)
                .map(|tab| Listed::Tab(*tab))
                .ok_or_else(gone)
        }
        Listed::Group(_) => {
            let first = brought.first().ok_or_else(gone)?;
            let group = first
                .state()
                .map_err(|error| error.to_string())?
                .group
                .ok_or_else(gone)?;
            Ok(Listed::Group(group))
        }
    }
}

// The item of a list the page names, and the Browser it is in.
fn listed(mt: MainThread, item: &ItemRef) -> Result<(Listed, Browser), String> {
    match item {
        ItemRef::Tab(id) => {
            let tab = BrowserTab::from_id(mt, *id).ok_or("There is no such tab.")?;
            let source = tab.browser().ok_or("There is no such tab.")?;
            Ok((Listed::Tab(tab), source))
        }
        ItemRef::Group(id) => {
            let group = TabGroup::parse(mt, id).ok_or("There is no such group.")?;
            let source = group.browser().ok_or("There is no such group.")?;
            Ok((Listed::Group(group), source))
        }
        ItemRef::Pin(_) => Err("A pin is not of the list.".into()),
    }
}

// The tabs that move as `item`: a group's, a tab's split's two, or the tab
// itself.
fn moving(source: &Browser, item: Listed) -> Result<Vec<BrowserTab>, String> {
    match item {
        Listed::Group(group) => Ok(tabs::in_group(source, group)),
        Listed::Tab(tab) => match tab.state().map_err(|error| error.to_string())?.split {
            Some(split) => tabs::in_split(split).map_err(|error| error.to_string()),
            None => Ok(vec![tab]),
        },
    }
}

// Validates the full destination before any cross-space or cross-profile move
// mutates or recreates tabs: item shape, pin target resolution, folder/group
// existence, and split target kind and availability.
fn may_land(
    state: &State,
    mt: MainThread,
    place: &Place,
    there: Option<&Browser>,
    item: Listed,
    count: usize,
    target: &Target,
) -> Result<(), String> {
    match (item, target) {
        (Listed::Group(_), Target::Tabs { .. } | Target::Pinned { .. }) => {}
        (Listed::Group(_), _) => return Err(NO_PLACE_FOR_GROUP.into()),
        (_, Target::Split { .. }) if count != 1 => {
            return Err("Only a tab alone makes a split with another.".into());
        }
        _ => {}
    }
    match target {
        Target::Favorites { .. } => {
            PinTarget::Favorites.resolve(state, place)?;
        }
        Target::Pinned { folder, .. } => {
            let resolved = PinTarget::Space { parent: *folder }.resolve(state, place)?;
            if folder.is_some() {
                pins::siblings(state, &resolved)?;
            }
        }
        Target::Tabs { group, .. } => {
            windows::profile_shown(state, place)?;
            if let Some(group) = group.as_deref() {
                let browser = there.ok_or("There is no such group.")?;
                group_of(mt, browser, Some(group))?;
            }
        }
        Target::Split {
            with: ItemRef::Tab(with),
            ..
        } => {
            let browser = there.ok_or("There is no such tab.")?;
            let target_tab = tab_of(mt, browser, *with)?;
            if matches!(item, Listed::Tab(tab) if tab == target_tab) {
                return Err("A tab makes no split with itself.".into());
            }
            if !tabs::roles::is_listed(state, target_tab) {
                return Err("That tab is not in the list.".into());
            }
            if tabs::split_of(target_tab).is_some() {
                return Err("Only a tab alone makes a split with another.".into());
            }
        }
        Target::Split {
            with: ItemRef::Pin(with),
            ..
        } => {
            pins::may_split_with(state, place, *with)?;
        }
        Target::Split {
            with: ItemRef::Group(_),
            ..
        } => return Err("A tab makes no split with a group.".into()),
    }
    Ok(())
}

// Puts `item`, of `browser` (the Browser of `place`), at `target`: a group,
// or a tab with its split. A tab's split is read now, as it is a new one once
// the tab has come from another Browser. A group comes with its ID.
fn land(
    state: &State,
    mt: MainThread,
    browser: &Browser,
    place: &Place,
    item: Listed,
    target: Target,
    captured: &HashMap<BrowserTab, PinPage>,
) -> Result<Moved, String> {
    let tab = match item {
        Listed::Tab(tab) => tab,
        Listed::Group(group) => return land_group(state, browser, place, group, target, captured),
    };
    let now = tab.state().map_err(|error| error.to_string())?;
    let pin = |target, index| {
        pins::pin_tab(state, browser, place, tab, target, index, captured)
            .map(|_| Moved::Pinned(target))
    };
    match target {
        Target::Tabs { group, index } => {
            let group = group_of(mt, browser, group.as_deref())?;
            let moved = match now.split {
                Some(split) => tabs::move_split(state, mt, browser, split, index, group),
                None => tabs::move_tab(state, mt, browser, tab, index, group),
            };
            moved.map_err(|error| error.to_string())?;
            Ok(Moved::Placed)
        }
        Target::Favorites { index } => pin(PinTarget::Favorites, index),
        Target::Pinned { folder, index } => pin(PinTarget::Space { parent: folder }, index),
        Target::Split {
            with: ItemRef::Tab(with),
            side,
        } => {
            let half = side.half();
            let (first, second) = half.order(tab, tab_of(mt, browser, with)?);
            tabs::split(first, second, half.layout).map_err(|error| error.to_string())?;
            Ok(Moved::Split { pin: false })
        }
        Target::Split {
            with: ItemRef::Pin(with),
            side,
        } => {
            pins::split_with(state, browser, place, with, tab, side.half(), captured)?;
            Ok(Moved::Split { pin: true })
        }
        Target::Split {
            with: ItemRef::Group(_),
            ..
        } => Err("A tab makes no split with a group.".into()),
    }
}

// Puts `group`, of `browser`, at `target`: a place in the list, outside any
// group, or among the pins, where it is kept as a folder of pinned tabs.
fn land_group(
    state: &State,
    browser: &Browser,
    place: &Place,
    group: TabGroup,
    target: Target,
    captured: &HashMap<BrowserTab, PinPage>,
) -> Result<Moved, String> {
    if group.browser().as_ref() != Some(browser) {
        return Err("The group did not come to the space.".into());
    }
    match target {
        Target::Tabs { index, .. } => {
            tabs::move_group(state, browser, group, index).map_err(|error| error.to_string())?;
            Ok(Moved::Placed)
        }
        Target::Pinned { folder, index } => {
            pins::keep_group(state, browser, place, group, folder, index, captured)?;
            Ok(Moved::Folder)
        }
        _ => Err(NO_PLACE_FOR_GROUP.into()),
    }
}

// The place of window `window` that `space` names, or its own in front.
fn place_of(state: &State, window: WindowId, space: Option<SpaceId>) -> Result<Place, String> {
    match space {
        Some(space) => Ok(Place::Space(space)),
        None => state
            .windows
            .get(window)
            .ok_or("The window is closing.")?
            .place()
            .ok_or_else(|| "The window is on no space.".into()),
    }
}

// The tab an ID from the page names, if it is `browser`'s.
fn tab_of(mt: MainThread, browser: &Browser, id: i32) -> Result<BrowserTab, String> {
    tabs::find_in_browser(mt, browser, id).ok_or_else(|| "There is no such tab.".into())
}

// The group the page names, if it names one: the group an item is to be in.
fn group_of(
    mt: MainThread,
    browser: &Browser,
    id: Option<&str>,
) -> Result<Option<TabGroup>, String> {
    let Some(id) = id else {
        return Ok(None);
    };
    let group = tabs::group(mt, browser, id).ok_or("There is no such group.")?;
    Ok(Some(group))
}
// Counts what each move did.
fn count_moves(state: &State, moved: Vec<Moved>) {
    for moved in moved {
        count_move(state, moved);
    }
}

fn count_move(state: &State, moved: Moved) {
    let event = match moved {
        Moved::Placed => return,
        Moved::Pinned(PinTarget::Favorites) => Event::TabPinned {
            to: analytics::PinTo::Favorites,
        },
        Moved::Pinned(PinTarget::Space { .. }) => Event::TabPinned {
            to: analytics::PinTo::Space,
        },
        Moved::Unpinned => Event::PinUnpinned,
        Moved::Split { pin: false } => Event::SplitOpened {
            from: SplitFrom::Tabs,
        },
        Moved::Split { pin: true } => Event::SplitOpened {
            from: SplitFrom::Pin,
        },
        Moved::Folder => Event::PinAdded {
            kind: analytics::PinKind::Folder,
        },
    };
    analytics::record(state, event);
}

// Counts what an address dropped on the sidebar made.
fn count_add(state: &State, added: Added) {
    analytics::record(
        state,
        match added {
            Added::Tab => Event::TabOpened {
                from: TabFrom::Drop,
            },
            Added::Pin => Event::PinAdded {
                kind: analytics::PinKind::Address,
            },
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn side_half_maps_edges_to_split_indices_and_layouts() {
        let left = Side::Left.half();
        assert_eq!((left.index, left.layout), (0, SplitLayout::SideBySide));
        let right = Side::Right.half();
        assert_eq!((right.index, right.layout), (1, SplitLayout::SideBySide));
        let top = Side::Top.half();
        assert_eq!((top.index, top.layout), (0, SplitLayout::Stacked));
        let bottom = Side::Bottom.half();
        assert_eq!((bottom.index, bottom.layout), (1, SplitLayout::Stacked));
    }

    #[test]
    fn destination_and_target_deserialize_tagged_variants() {
        let fav: Destination =
            serde_json::from_value(json!({ "space": null, "to": "favorites", "index": 2 }))
                .unwrap();
        assert_eq!(fav.space, None);
        assert!(matches!(fav.target, Target::Favorites { index: Some(2) }));

        let pinned: Destination = serde_json::from_value(
            json!({ "space": 3, "to": "pinned", "folder": 9, "index": null }),
        )
        .unwrap();
        assert_eq!(pinned.space, Some(3));
        assert!(matches!(
            pinned.target,
            Target::Pinned {
                folder: Some(9),
                index: None
            }
        ));

        let tabs: Destination =
            serde_json::from_value(json!({ "space": 4, "to": "tabs", "group": "g1", "index": 1 }))
                .unwrap();
        assert!(matches!(
            tabs.target,
            Target::Tabs {
                group: Some(ref g),
                index: 1
            } if g == "g1"
        ));

        let split: Destination = serde_json::from_value(
            json!({ "space": 4, "to": "split", "with": { "pin": 5 }, "side": "bottom" }),
        )
        .unwrap();
        assert!(matches!(
            split.target,
            Target::Split {
                with: ItemRef::Pin(5),
                side: Side::Bottom
            }
        ));
    }
}
