// Pins: tabs, splits and folders the user keeps, drawn as favourites (a
// profile's, which each of its spaces shows) or as a space's pins. They are
// kept in the app's database (db/pins.rs), not as Chromium's bookmarks.
//
// A pin opens in place: a tab of the window's Browser claims it
// (tabs/roles.rs), which pins the tab in Chromium's sense so it is never in
// the list's order, and the sidebar draws the tab on the pin's row. A pin
// and its tab are one: the tab may navigate away and come back, and closing
// it leaves the pin unopened, while removing the pin closes it. A window has
// one tab for each pin: a favourite's moves to whichever of the window's
// spaces opens it (`bring`), and other windows have their own. What an
// open pin keeps, and its tabs in a Browser, are in open.rs, and the pins
// are settled as Chromium changes their tabs in settle.rs. Taking pins to
// the sidebar's list is list.rs's, moving them moving.rs's, and closing and
// deleting them closing.rs's. A pin's tab never lasts: it is kept out of
// Chromium's session, so a restore brings none back.

mod closing;
mod list;
mod moving;
mod open;
mod settle;

pub use closing::{close, close_then, delete};
use closing::{close_where, remove};
pub use list::{split_in_list, split_pins, to_list};
use moving::come_here;
pub use moving::{goes_to_another_profile, move_by, move_pin};
pub use settle::settle;

use std::rc::Rc;

use wren::{Browser, BrowserTab, Error, MainThread, SplitLayout, SplitState, TabGroup};

use crate::app::{State, strings};
use crate::db::{Db, NewPin, PinId, PinKind, PinLayout, PinPage, PinPlace, PinRow, SpaceId};
use crate::features::analytics::{self, Event};
use crate::features::tabs;
use crate::features::tabs::roles;
use crate::features::windows::{self, BrowserWindow, Place};

/// What `pins/` keeps between calls: cached rows of open pins (open.rs).
#[derive(Default)]
pub struct Pins {
    pub(crate) open: open::Open,
}

const FOLDER_IS_NO_TAB: &str = "A folder can't be a tab.";

/// Where a pin goes, as the page and the menus name it: the favourites of
/// the place's profile, or the place's space's pins.
#[derive(Clone, Copy, Debug)]
pub enum PinTarget {
    Favorites,
    Space { parent: Option<PinId> },
}

impl PinTarget {
    /// The place in the database a pin goes to from a window on `place`. A
    /// window on a profile has its favourites and no pins; an off-the-record
    /// one has neither.
    pub fn resolve(self, state: &State, place: &Place) -> Result<PinPlace, String> {
        self.resolve_in(&state.db, place)
    }

    fn resolve_in(self, db: &Db, place: &Place) -> Result<PinPlace, String> {
        match (self, place) {
            (
                _,
                Place::Profile {
                    off_the_record: true,
                    ..
                },
            ) => Err("An incognito window keeps no pins.".into()),
            (PinTarget::Favorites, _) => {
                let profile = profile_in(db, place)?.ok_or("That space is gone.")?;
                Ok(PinPlace::Favorites { profile })
            }
            (PinTarget::Space { parent }, Place::Space(space)) => Ok(PinPlace::Space {
                space: *space,
                parent,
            }),
            (PinTarget::Space { .. }, Place::Profile { .. }) => {
                Err("A window on a profile has no pins.".into())
            }
        }
    }
}

/// Makes `tab` a pin of `place`, at `index` (None: last), which it claims:
/// the tab leaves the list and is drawn as the pin. A tab in a split goes with
/// the other, as one split pin. Answers the pin's ID.
pub fn pin_tab(
    state: &State,
    browser: &Browser,
    place: &Place,
    tab: BrowserTab,
    target: PinTarget,
    index: Option<usize>,
) -> Result<PinId, String> {
    let to = target.resolve(state, place)?;
    let split = tabs::split_of(tab).and_then(|split| Some((split, split.state().ok()?)));
    let id = match split {
        Some((
            split,
            SplitState {
                first: Some(first),
                second: Some(second),
                layout,
                ratio,
            },
        )) => {
            let pin = NewPin::Split {
                first: page_of(first),
                second: page_of(second),
                layout: pin_layout(layout),
                ratio,
            };
            let id = state.db.create_pin(&to, index, pin)?;
            split.unsplit().map_err(|error| error.to_string())?;
            let sides = vec![(first, page_of(first)), (second, page_of(second))];
            open::link(state, browser, id, sides, Some((layout, ratio)))
                .map_err(|error| error.to_string())?;
            id
        }
        _ => {
            let id = state.db.create_pin(&to, index, NewPin::Tab(page_of(tab)))?;
            open::link(state, browser, id, vec![(tab, page_of(tab))], None)
                .map_err(|error| error.to_string())?;
            id
        }
    };
    crate::ipc::broadcast_pins(state);
    Ok(id)
}

/// Makes an unopened pin of `place` on an address dropped on the sidebar,
/// at `index` (None: last). It goes by the address until it is first open
/// on its page (`keep_look`).
pub fn add_address(
    state: &State,
    place: &Place,
    url: &str,
    target: PinTarget,
    index: Option<usize>,
) -> Result<PinId, String> {
    if !tabs::opens_from_outside(url) {
        return Err("Only a web address or a file's can be pinned.".into());
    }
    let to = target.resolve(state, place)?;
    let page = PinPage {
        url: url.into(),
        title: url.into(),
        favicon: None,
    };
    let id = state.db.create_pin(&to, index, NewPin::Tab(page))?;
    crate::ipc::broadcast_pins(state);
    Ok(id)
}

/// Makes a folder named "New Folder" among a space's pins, as the user asks
/// for one, and answers its ID.
pub fn new_folder(
    state: &State,
    space: SpaceId,
    parent: Option<PinId>,
    index: Option<usize>,
) -> Result<PinId, String> {
    let place = PinPlace::Space { space, parent };
    let folder = NewPin::Folder {
        name: strings::sidebar::folders::NEW_FOLDER.into(),
    };
    let id = state.db.create_pin(&place, index, folder)?;
    crate::ipc::broadcast_pins(state);
    let kind = analytics::PinKind::Folder;
    state.analytics.record(Event::PinAdded { kind });
    Ok(id)
}

/// Names pin `id`; with none, or nothing but spaces, its page's title names
/// it again.
pub fn rename(state: &State, id: PinId, name: Option<&str>) -> Result<(), String> {
    state.db.rename_pin(id, name)?;
    crate::ipc::broadcast_pins(state);
    Ok(())
}

/// Opens folder `id`, or closes it.
pub fn set_folder_open(state: &State, id: PinId, open: bool) -> Result<(), String> {
    state.db.set_folder_open(id, open)?;
    crate::ipc::broadcast_pins(state);
    Ok(())
}

/// Makes `group`, of `browser`'s list, a folder among the pins of the space
/// of `place`, in `parent` at `index` (None: last), and answers the folder's
/// ID. The folder takes the group's title, or "New Folder" for an untitled
/// one, and the group's tabs are pinned into it in their order, a split as
/// one split pin. The group ends as its last tab is pinned, and its colour
/// with it, as a folder has none. A folded group makes a folded folder.
pub fn keep_group(
    state: &State,
    browser: &Browser,
    place: &Place,
    group: TabGroup,
    parent: Option<PinId>,
    index: Option<usize>,
) -> Result<PinId, String> {
    let to = PinTarget::Space { parent }.resolve(state, place)?;
    let grouped = tabs::in_group(browser, group);
    let info = group.info().ok();
    let folded = info.as_ref().is_some_and(|info| info.collapsed);
    let name = match info {
        Some(info) if !info.title.trim().is_empty() => info.title,
        _ => strings::sidebar::folders::NEW_FOLDER.into(),
    };
    let folder = state.db.create_pin(&to, index, NewPin::Folder { name })?;
    let inside = PinTarget::Space {
        parent: Some(folder),
    };
    for tab in grouped {
        // A split's second tab was pinned with its first.
        if roles::pin_of(state, tab).is_none() {
            pin_tab(state, browser, place, tab, inside, None)?;
        }
    }
    if folded {
        state.db.set_folder_open(folder, false)?;
    }
    crate::ipc::broadcast_pins(state);
    Ok(folder)
}

/// The pins of `place`, in order: a profile's favourites, or those at the
/// top of a space's pins or in one of its folders.
pub fn siblings(state: &State, place: &PinPlace) -> Result<Vec<PinId>, String> {
    let rows = match place {
        PinPlace::Favorites { profile } => state.db.favorites(profile)?,
        PinPlace::Space { space, parent } => {
            let all = state.db.space_pins(*space)?;
            match parent {
                Some(folder) => in_folder(all, *folder).ok_or("That folder is gone.")?,
                None => all,
            }
        }
    };
    Ok(rows.into_iter().map(|row| row.id).collect())
}

// What is in `folder`, which is among `rows` or in a folder of them.
fn in_folder(rows: Vec<PinRow>, folder: PinId) -> Option<Vec<PinRow>> {
    rows.into_iter().find_map(|row| match row.kind {
        PinKind::Folder { items, .. } if row.id == folder => Some(items),
        PinKind::Folder { items, .. } => in_folder(items, folder),
        _ => None,
    })
}

/// Opens pin `id` in `browser`, the window's on `place`: selects its tab if
/// it is open there or in another space of the window, which it moves here
/// from (`bring`), or else opens it there, in a tab that claims it. A split
/// pin opens its two pages as a split.
pub fn open(state: &State, browser: &Browser, place: &Place, id: PinId) -> Result<(), String> {
    let pin = pin_for(state, place, id)?;
    if let Some(tab) = bring(state, browser, id, true)? {
        return tabs::activate(state, tab).map_err(|error| error.to_string());
    }
    match pin.kind {
        PinKind::Tab(page) => {
            let tab = browser
                .add_tab(&page.url, None, true)
                .map_err(|error| error.to_string())?;
            open::link(state, browser, id, vec![(tab, page)], None)
                .map_err(|error| error.to_string())?;
        }
        PinKind::Split {
            first,
            second,
            layout,
            ratio,
        } => {
            let one = browser
                .add_tab(&first.url, None, true)
                .map_err(|error| error.to_string())?;
            let two = browser
                .add_tab(&second.url, None, false)
                .map_err(|error| error.to_string())?;
            let split = Some((split_layout(layout), ratio));
            let sides = vec![(one, first), (two, second)];
            if let Err(error) = open::link(state, browser, id, sides, split) {
                let _ = tabs::closes::try_close(
                    state,
                    browser,
                    &[one, two],
                    tabs::closes::CloseOptions::best_effort(),
                );
                return Err(error.to_string());
            }
        }
        PinKind::Folder { .. } => return Err("A folder does not open.".into()),
    }
    Ok(())
}

/// Makes tab pin `id` a split of its page and `tab`'s, `tab` in `half` of
/// it, as a tab of the list dropped on half of the pin's row, or on an edge
/// of its page, does: `tab` leaves the list, and the two open as the pin's
/// split, where the pin is kept. An unopened pin opens first. The pin
/// dropped on half of the tab's row goes to the list instead
/// (`split_in_list`).
pub fn split_with(
    state: &State,
    browser: &Browser,
    place: &Place,
    id: PinId,
    tab: BrowserTab,
    half: tabs::SplitHalf,
) -> Result<(), String> {
    if !matches!(pin_for(state, place, id)?.kind, PinKind::Tab(_)) {
        return Err("Only a tab pin makes a split with a tab.".into());
    }
    if roles::pin_of(state, tab).is_some() {
        return Err("That tab is a pin's.".into());
    }
    open(state, browser, place, id)?;
    let own = open::opening(state, browser, id)
        .and_then(|opening| opening.tabs().first().copied())
        .ok_or("The pin did not open.")?;
    let kept = open::kept(state, id).and_then(|kept| kept.pages.first().cloned());
    let own_page = kept.ok_or("The pin did not open.")?;
    let page = page_of(tab);
    if tab.state().is_ok_and(|state| state.split.is_some()) {
        unsplit(tab)?;
    }
    let (first, second) = half.order((tab, page.clone()), (own, own_page));
    let sides = vec![first, second];
    // Should the two not make a split, the pin's tabs are no longer whole,
    // and it becomes a tab pin again as it is settled (settle.rs).
    let linked = open::tab_to_split(
        state,
        browser,
        id,
        (half.index, &page),
        sides,
        (half.layout, 0.5),
    );
    crate::ipc::broadcast_pins(state);
    linked?;
    tabs::activate(state, tab).map_err(|error| error.to_string())
}

/// Opens pin `id` in `window`, as `open` does in its Browser; a place
/// without a Browser gets one first, as the omnibox's does. `done` hears how
/// it went.
pub fn open_in(
    state: &Rc<State>,
    mt: MainThread,
    window: &BrowserWindow,
    id: PinId,
    done: impl FnOnce(Result<(), String>) + 'static,
) {
    let Some(place) = window.place() else {
        return done(Err("The window is on no space.".into()));
    };
    if let Some(browser) = window.browser() {
        return done(open(state, &browser, &place, id));
    }
    let (inner, window) = (state.clone(), window.id);
    let requested = place.clone();
    windows::open_browser(state, mt, window, place, move || {
        let opened = inner
            .windows
            .get(window)
            .and_then(|window| window.browser_of(&requested))
            .ok_or_else(|| "The window has no Browser.".to_string())
            .and_then(|browser| open(&inner, &browser, &requested, id));
        done(opened);
    });
}

/// Opens the favourite at `index` of those `window` shows, or selects its
/// tab, as ⌘1 to ⌘9 do. Past the last, nothing.
pub fn open_favorite(state: &Rc<State>, mt: MainThread, window: &BrowserWindow, index: usize) {
    let Some(place) = window.place() else {
        return;
    };
    let favorites = PinTarget::Favorites
        .resolve(state, &place)
        .and_then(|found| match found {
            PinPlace::Favorites { profile } => state.db.favorites(&profile),
            PinPlace::Space { .. } => Ok(Vec::new()),
        });
    let Some(favorite) = favorites.ok().and_then(|all| all.into_iter().nth(index)) else {
        return;
    };
    open_in(state, mt, window, favorite.id, |opened| {
        if let Err(error) = opened {
            eprintln!("Wren opened no favourite: {error}");
        }
    });
}

/// Moves the pin's tabs to `browser` from another Browser of its window
/// that has them, shown there if `activate`, and answers its first tab;
/// None if the window has the pin open nowhere. A favourite has one tab in
/// a window, which moves to the space that opens it. A peek in front of one
/// of the tabs goes with it (peeks/).
fn bring(
    state: &State,
    browser: &Browser,
    id: PinId,
    activate: bool,
) -> Result<Option<BrowserTab>, String> {
    let Some((from, opening)) = open::opening_near(state, browser, id) else {
        return Ok(None);
    };
    let tabs = opening.tabs();
    if from != *browser {
        tabs::move_here(state, browser, &tabs::with_peeks(state, &tabs), activate)
            .map_err(|error| error.to_string())?;
    }
    Ok(tabs.first().copied())
}

/// Makes the open tab pin's tab in `browser` a tab of the list, and answers
/// it, as Split does with the tab behind a peek. The pin stays where it is,
/// unopened in `browser`, as it is when its tab closes, and opens a new tab
/// when next clicked. Chromium unpins the tab, which puts it first in the
/// list.
pub fn unlink(state: &State, browser: &Browser, id: PinId) -> Result<BrowserTab, String> {
    let opening = open::opening(state, browser, id).ok_or("That pin is not open.")?;
    let [tab] = opening.tabs()[..] else {
        return Err("Only a tab pin's tab leaves it alone.".into());
    };
    roles::release(state, tab);
    Ok(tab)
}

/// Takes the open pin's tab on `side` back to the pin's page, and selects
/// it, moving the pin's tabs here from another space of the window first.
pub fn back(state: &State, browser: &Browser, id: PinId, side: usize) -> Result<(), String> {
    bring(state, browser, id, true)?;
    let opening = open::opening(state, browser, id).ok_or("That pin is not open.")?;
    let tab = opening.sides.get(side).copied().flatten();
    let tab = tab.ok_or("The pin's tab is gone.")?;
    let kept = open::kept(state, id).ok_or("That pin is not open.")?;
    let page = kept.pages.get(side).ok_or("The pin has no such side.")?;
    tab.navigate(&page.url).map_err(|error| error.to_string())?;
    tabs::activate(state, tab).map_err(|error| error.to_string())
}

/// A pin open in a Browser: its tabs, in its order, and whether each is
/// away from the pin's page.
pub struct OpenPin {
    pub pin: PinId,
    pub tabs: Vec<BrowserTab>,
    pub away: Vec<bool>,
}

/// The pins open in `browser`. One a tab of which has gone this moment is
/// left out; `settle` ends it.
pub fn open_pins(state: &State, browser: &Browser) -> Vec<OpenPin> {
    open::openings(state, browser)
        .into_iter()
        .filter_map(|opening| open_pin_of(state, opening))
        .collect()
}

/// Pin `id`, if it is open in `browser` or another Browser of its window,
/// as `open_pins` has it: what a window's menus act on, whichever of its
/// spaces has the pin's tab.
pub fn open_pin(state: &State, browser: &Browser, id: PinId) -> Option<OpenPin> {
    open_pin_of(state, open::opening_near(state, browser, id)?.1)
}

// An opening as `open_pins` has it, if it is whole and matches the pin's kept
// page count.
fn open_pin_of(state: &State, opening: open::Opening) -> Option<OpenPin> {
    let tabs = opening.whole()?;
    let away = open::read_kept(state, opening.pin, |kept| {
        (kept.pages.len() == tabs.len()).then(|| {
            kept.pages
                .iter()
                .zip(&tabs)
                .map(|(page, tab)| is_away(&page.url, &tab.url()))
                .collect()
        })
    })??;
    Some(OpenPin {
        pin: opening.pin,
        tabs,
        away,
    })
}

/// Makes the pages of the open pin's tabs in `browser`'s window that are
/// away the pin's own: it keeps where they are now, in every Browser it is
/// open in.
pub fn update_url(state: &State, browser: &Browser, id: PinId) -> Result<(), String> {
    let open = open_pin(state, browser, id).ok_or("That pin is not open.")?;
    for (side, tab) in open.tabs.iter().enumerate() {
        if open.away[side] {
            open::set_page(state, id, side, &page_of(*tab))?;
        }
    }
    // Nothing of its tabs changed to tell the page they are home, in each
    // Browser the pin is open in.
    let mut told: Vec<Browser> = Vec::new();
    for (tab, _) in roles::claims_of(state, id) {
        let Some(each) = tab.browser().filter(|each| !told.contains(each)) else {
            continue;
        };
        if let Some(window) = state.windows.of(&each) {
            crate::ipc::send_tabs(state, &window, &each);
        }
        told.push(each);
    }
    crate::ipc::broadcast_pins(state);
    Ok(())
}

/// Whether a tab on `url` is away from a pin's page on `pinned`: on another
/// page, ignoring the fragment, `http` against `https`, and an empty path
/// against "/".
pub fn is_away(pinned: &str, url: &str) -> bool {
    same_page(pinned) != same_page(url)
}

fn same_page(url: &str) -> String {
    let url = url.split('#').next().unwrap_or_default();
    let Some(rest) = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
    else {
        return url.to_owned();
    };
    let host = rest.find(['/', '?']).unwrap_or(rest.len());
    let (host, path) = rest.split_at(host);
    let slash = if path.starts_with('/') { "" } else { "/" };
    format!("https://{host}{slash}{path}")
}

// Takes the split `tab` is in apart, and answers its layout and ratio, to
// make it again.
fn unsplit(tab: BrowserTab) -> Result<(SplitLayout, f64), String> {
    let split = tabs::split_of(tab).ok_or("The tabs are in no split.")?;
    let state = split.state().map_err(|error| error.to_string())?;
    split.unsplit().map_err(|error| error.to_string())?;
    Ok((state.layout, state.ratio))
}

// The profile whose favourites and pins a window on `place` shows: its
// space's, or its own. None for an off-the-record side, which keeps none,
// or a space that has gone.
fn profile_of(state: &State, place: &Place) -> Result<Option<String>, String> {
    profile_in(&state.db, place)
}

fn profile_in(db: &Db, place: &Place) -> Result<Option<String>, String> {
    match place {
        Place::Space(space) => Ok(db.space(*space)?.map(|row| row.profile)),
        Place::Profile {
            id,
            off_the_record: false,
        } => Ok(Some(id.clone())),
        Place::Profile { .. } => Ok(None),
    }
}

// Pin `id`'s row, wherever it is kept.
fn pin_row(state: &State, id: PinId) -> Result<PinRow, String> {
    Ok(state.db.pin(id)?.ok_or("That pin is gone.")?.2)
}

// Whether the window on `place` shows a pin of `profile`, kept in `space`
// or, with none, among the favourites.
fn shows(
    state: &State,
    place: &Place,
    profile: &str,
    space: Option<SpaceId>,
) -> Result<bool, String> {
    shows_in(&state.db, place, profile, space)
}

fn shows_in(db: &Db, place: &Place, profile: &str, space: Option<SpaceId>) -> Result<bool, String> {
    Ok(match space {
        Some(space) => place.space() == Some(space),
        None => profile_in(db, place)?.as_deref() == Some(profile),
    })
}

// Pin `id`, as the window on `place` may open it: a favourite of the place's
// profile, or a pin of its space.
fn pin_for(state: &State, place: &Place, id: PinId) -> Result<PinRow, String> {
    let (profile, space, pin) = state.db.pin(id)?.ok_or("That pin is gone.")?;
    if shows(state, place, &profile, space)? {
        Ok(pin)
    } else {
        Err("That pin is not this window's.".into())
    }
}

fn pin_layout(layout: SplitLayout) -> PinLayout {
    match layout {
        SplitLayout::Stacked => PinLayout::Stacked,
        _ => PinLayout::SideBySide,
    }
}

fn split_layout(layout: PinLayout) -> SplitLayout {
    match layout {
        PinLayout::Stacked => SplitLayout::Stacked,
        PinLayout::SideBySide => SplitLayout::SideBySide,
    }
}

// `tab`'s page, as it is now.
fn page_of(tab: BrowserTab) -> PinPage {
    PinPage {
        url: tab.url(),
        title: tab.title(),
        favicon: tab.favicon_png(),
    }
}
#[cfg(test)]
mod tests;
