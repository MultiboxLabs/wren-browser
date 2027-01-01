// Pins: tabs, splits and folders the user keeps, drawn as favourites (a
// profile's, which each of its spaces shows) or as a space's pins. They are
// kept in the app's database (db/pins/), not as Chromium's bookmarks.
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
// deleting them closing.rs's. Favourites kept open in the background are
// keep_warm.rs's. A pin's tab never lasts: it is kept out of Chromium's
// session, so a restore brings none back.

mod closing;
pub mod keep_warm;
mod list;
mod moving;
mod open;
mod settle;

pub use closing::{close, close_many, close_then, delete, delete_many};
use closing::{close_left, close_where, let_go, remove};
use list::{ListedGroup, split_again};
pub use list::{split_in_list, split_pins, to_list};
pub use moving::{goes_to_another_profile, move_by, move_pin};
pub use open::kept_page;
pub use settle::settle;

use std::collections::HashMap;
use std::rc::Rc;

use wren::{Browser, BrowserTab, Error, MainThread, SplitLayout, SplitState, TabGroup};

use crate::app::{State, strings};
use crate::db::{Db, NewPin, PinId, PinKind, PinLayout, PinPage, PinPlace, PinRow, SpaceId};
use crate::features::analytics::{self, Event};
use crate::features::clipboard;
use crate::features::tabs;
use crate::features::tabs::roles;
use crate::features::windows::{self, BrowserWindow, Place};

/// What `pins/` keeps between calls: cached rows of open pins (open.rs), and
/// the windows whose favourites kept warm are to be checked (keep_warm.rs).
#[derive(Default)]
pub struct Pins {
    pub(crate) open: open::Open,
    checks: keep_warm::Checks,
}

/// A Browser closed: forget cached metadata for pins that no longer have any
/// open tab. Its window's other Browsers may show the favourites it had open.
pub fn browser_closed(state: &Rc<State>, browser: &Browser) {
    open::forget_unopened(state);
    keep_warm::check_soon(state, browser);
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
/// the other, as one split pin. `captured` supplies pre-recreation title and
/// favicon for tabs brought from another profile. Answers the pin's ID.
pub fn pin_tab(
    state: &State,
    browser: &Browser,
    place: &Place,
    tab: BrowserTab,
    target: PinTarget,
    index: Option<usize>,
    captured: &HashMap<BrowserTab, PinPage>,
) -> Result<PinId, String> {
    let id = pin_tab_quiet(state, browser, place, tab, target, index, captured)?;
    crate::ipc::broadcast_pins(state);
    Ok(id)
}

fn pin_tab_quiet(
    state: &State,
    browser: &Browser,
    place: &Place,
    tab: BrowserTab,
    target: PinTarget,
    index: Option<usize>,
    captured: &HashMap<BrowserTab, PinPage>,
) -> Result<PinId, String> {
    let to = target.resolve(state, place)?;
    let split = tabs::split_of(tab).and_then(|split| Some((split, split.state().ok()?)));
    match split {
        Some((
            split,
            SplitState {
                first: Some(first),
                second: Some(second),
                layout,
                ratio,
            },
        )) => {
            let first_page = page_for(first, captured);
            let second_page = page_for(second, captured);
            let pin = NewPin::Split {
                first: first_page.clone(),
                second: second_page.clone(),
                layout: pin_layout(layout),
                ratio,
            };
            let id = state.db.create_pin(&to, index, pin)?;
            let linked = split
                .unsplit()
                .and_then(|()| {
                    let sides = vec![(first, first_page), (second, second_page)];
                    open::link(state, browser, id, sides, Some((layout, ratio)))
                })
                .map_err(|error| error.to_string());
            if let Err(error) = linked {
                rollback_pin(state, id);
                if let Err(error) = split_again(first, second, layout, ratio) {
                    eprintln!("Wren could not split a failed pin's tabs again: {error:?}");
                }
                return Err(error);
            }
            Ok(id)
        }
        _ => {
            let page = page_for(tab, captured);
            let id = state.db.create_pin(&to, index, NewPin::Tab(page.clone()))?;
            if let Err(error) = open::link(state, browser, id, vec![(tab, page)], None) {
                rollback_pin(state, id);
                return Err(error.to_string());
            }
            Ok(id)
        }
    }
}

fn rollback_pin(state: &State, id: PinId) {
    for (tab, _) in roles::claims_of(state, id) {
        roles::release(state, tab);
    }
    open::forget_unopened(state);
    if let Err(error) = state.db.delete_pin(id) {
        eprintln!("Wren could not roll back a failed pin: {error}");
    }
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
    analytics::record(state, Event::PinAdded { kind });
    Ok(id)
}

/// Makes a folder named "New Folder" beside pin `id` among its space's pins
/// (or in its folder), at `id`'s index plus `after`.
pub fn new_folder_beside(state: &State, id: PinId, after: usize) -> Result<PinId, String> {
    let (space, parent, index) = space_spot(state, id)?;
    new_folder(state, space, parent, Some(index + after))
}

/// Makes a folder named "New Folder" inside folder `folder`, at the end.
pub fn new_folder_in(state: &State, folder: PinId) -> Result<PinId, String> {
    let (space, _, _) = space_spot(state, folder)?;
    new_folder(state, space, Some(folder), None)
}

fn space_spot(state: &State, id: PinId) -> Result<(SpaceId, Option<PinId>, usize), String> {
    match state.db.pin_place(id)?.ok_or("That pin is gone.")? {
        (PinPlace::Space { space, parent }, index) => Ok((space, parent, index)),
        _ => Err("A folder can only be among a space's pins.".into()),
    }
}

/// The favourites and space pins shown for a place.
pub struct ListedPins {
    pub favorites: Vec<PinRow>,
    pub pinned: Vec<PinRow>,
}

/// Lists the favourites and pins visible for `place`: a space shows its
/// profile's favourites and its own pins; a persistent profile window shows
/// its favourites and no pins; an off-the-record or absent place shows neither.
pub fn list(state: &State, place: Option<Place>) -> Result<ListedPins, String> {
    list_in(&state.db, place)
}

fn list_in(db: &Db, place: Option<Place>) -> Result<ListedPins, String> {
    match place {
        Some(Place::Space(space)) => {
            let profile = db.space(space)?.ok_or("That space is gone.")?.profile;
            Ok(ListedPins {
                favorites: db.favorites(&profile)?,
                pinned: db.space_pins(space)?,
            })
        }
        Some(Place::Profile {
            id,
            off_the_record: false,
        }) => Ok(ListedPins {
            favorites: db.favorites(&id)?,
            pinned: Vec::new(),
        }),
        Some(Place::Profile {
            off_the_record: true,
            ..
        })
        | None => Ok(ListedPins {
            favorites: Vec::new(),
            pinned: Vec::new(),
        }),
    }
}

/// Pin `id` and its space (None for a favourite).
pub fn find(state: &State, id: PinId) -> Result<(Option<SpaceId>, PinRow), String> {
    let (_, space, pin) = state.db.pin(id)?.ok_or("That pin is gone.")?;
    Ok((space, pin))
}

/// Verifies pin `id` is a pinned tab or split in `space` (not a folder or
/// favourite) and returns it.
pub fn check_space_tab(state: &State, space: SpaceId, id: PinId) -> Result<PinId, String> {
    let (of, pin) = find(state, id)?;
    if of != Some(space) || matches!(pin.kind, PinKind::Folder { .. }) {
        return Err("Only pinned tabs of the space are marked together.".into());
    }
    Ok(id)
}

/// Every folder in `space`, in tree order, each by its ID and name.
pub fn folders_in_space(state: &State, space: SpaceId) -> Result<Vec<(PinId, String)>, String> {
    folders_in_db(&state.db, space)
}

fn folders_in_db(db: &Db, space: SpaceId) -> Result<Vec<(PinId, String)>, String> {
    let mut folders = Vec::new();
    collect_folders(db.space_pins(space)?, &mut folders);
    Ok(folders)
}

fn collect_folders(rows: Vec<PinRow>, folders: &mut Vec<(PinId, String)>) {
    for row in rows {
        if let PinKind::Folder { items, .. } = row.kind {
            folders.push((row.id, row.name.unwrap_or_default()));
            collect_folders(items, folders);
        }
    }
}

/// Copies the saved address and title of pin `id`'s `side` to the clipboard.
pub fn copy_link(state: &State, place: &Place, id: PinId, side: usize) -> Result<(), String> {
    let pin = pin_row(state, id)?;
    let page = match (&pin.kind, side) {
        (PinKind::Tab(page), _) => Some(page),
        (PinKind::Split { first, .. }, 0) => Some(first),
        (PinKind::Split { second, .. }, 1) => Some(second),
        _ => None,
    }
    .ok_or("The pin has no such side.")?;
    clipboard::copy_link(
        &page.url,
        Some(page.title.clone()),
        place.is_off_the_record(),
    )
    .map_err(|error| error.to_string())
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
/// of `place`, at `to`: in a folder, if one is named, and at an index (None:
/// last). Answers the folder's ID. The folder takes the group's title, or
/// "New Folder" for an untitled one, and the group's tabs are pinned into it
/// in their order, a split as one split pin. The group ends as its last tab
/// is pinned, and its colour with it, as a folder has none. A folded group
/// makes a folded folder. If a tab can't be pinned, the folder goes, and the
/// group is as it was (`ListedGroup`). Broadcasts pins once after all
/// mutations.
pub fn keep_group(
    state: &State,
    mt: MainThread,
    browser: &Browser,
    place: &Place,
    group: TabGroup,
    to: (Option<PinId>, Option<usize>),
    captured: &HashMap<BrowserTab, PinPage>,
) -> Result<PinId, String> {
    let (parent, index) = to;
    let to = PinTarget::Space { parent }.resolve(state, place)?;
    let before = ListedGroup::read(state, browser, group).map_err(|error| error.to_string())?;
    let name = match before.info.title.trim() {
        "" => strings::sidebar::folders::NEW_FOLDER.into(),
        _ => before.info.title.clone(),
    };
    let folder = state.db.create_pin(&to, index, NewPin::Folder { name })?;
    let inside = PinTarget::Space {
        parent: Some(folder),
    };
    let result = (|| {
        if before.info.collapsed {
            state.db.set_folder_open(folder, false)?;
        }
        for tab in before.rows.iter().filter_map(|row| row.tabs.first()) {
            pin_tab_quiet(state, browser, place, *tab, inside, None, captured)?;
        }
        Ok(folder)
    })();
    if result.is_err() {
        before.restore(state, mt, browser);
        rollback_pin(state, folder);
    }
    crate::ipc::broadcast_pins(state);
    result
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

/// How `open` opens a pin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Opens {
    /// For the user to see: its tab is selected, and comes from another space
    /// of the window if it is open there.
    InFront,
    /// Behind what is on show, which stays so: a pin the window has open
    /// already stays as it is, in whichever space.
    InBackground,
}

/// Opens pin `id` in `browser`, the window's on `place`, as `opens` says, in
/// a tab that claims it, unless the window has it open: then that tab is
/// selected here (`bring`), or let be. A split pin opens its two pages as a
/// split. If it can't open whole, the tabs made for it close, and it stays
/// unopened.
fn open(
    state: &State,
    browser: &Browser,
    place: &Place,
    id: PinId,
    opens: Opens,
) -> Result<(), String> {
    let pin = pin_for(state, place, id)?;
    match opens {
        Opens::InFront => {
            if let Some(tab) = bring(state, browser, id, true)? {
                return tabs::activate(state, tab).map_err(|error| error.to_string());
            }
        }
        Opens::InBackground => {
            if open::opening_near(state, browser, id).is_some() {
                return Ok(());
            }
        }
    }
    let activate = opens == Opens::InFront;
    let mut made = Vec::new();
    let mut add = |url: &str, activate| {
        let tab = browser.add_tab(url, None, activate)?;
        made.push(tab);
        Ok::<_, Error>(tab)
    };
    let opened = match pin.kind {
        PinKind::Tab(page) => add(&page.url, activate)
            .and_then(|tab| open::link(state, browser, id, vec![(tab, page)], None)),
        PinKind::Split {
            first,
            second,
            layout,
            ratio,
        } => add(&first.url, activate)
            .and_then(|one| Ok((one, add(&second.url, false)?)))
            .and_then(|(one, two)| {
                let split = Some((split_layout(layout), ratio));
                open::link(state, browser, id, vec![(one, first), (two, second)], split)
            }),
        PinKind::Folder { .. } => return Err("A folder does not open.".into()),
    };
    opened.map_err(|error| {
        // They give up their claims first, or a split pin that lost one of
        // its tabs would become a tab pin of the other (settle.rs).
        let_go(state, made);
        open::forget_unopened(state);
        error.to_string()
    })
}

/// Whether pin `id` in `place` may become a split with another tab: it must be
/// shown in `place` and be a single tab pin (not a split or folder).
pub fn may_split_with(state: &State, place: &Place, id: PinId) -> Result<(), String> {
    if !matches!(pin_for(state, place, id)?.kind, PinKind::Tab(_)) {
        return Err("Only a tab pin makes a split with a tab.".into());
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
    captured: &HashMap<BrowserTab, PinPage>,
) -> Result<(), String> {
    may_split_with(state, place, id)?;
    if roles::pin_of(state, tab).is_some() {
        return Err("That tab is a pin's.".into());
    }
    open(state, browser, place, id, Opens::InFront)?;
    let own = open::opening(state, browser, id)
        .and_then(|opening| opening.tabs().first().copied())
        .ok_or("The pin did not open.")?;
    let kept = open::kept_page(state, id, 0);
    let own_page = kept.ok_or("The pin did not open.")?;
    let page = page_for(tab, captured);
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
        return done(open(state, &browser, &place, id, Opens::InFront));
    }
    let inner = state.clone();
    let requested = place.clone();
    windows::with_browser_of(state, mt, window.id, place, move |result| {
        let opened =
            result.and_then(|browser| open(&inner, &browser, &requested, id, Opens::InFront));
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
        tabs::move_here(browser, &tabs::with_peeks(state, &tabs), activate)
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

/// Gives `to`, a tab of the same Browser, the tab pin that `from` is open for,
/// as a peek that comes back takes the place of the tab behind it (peeks/).
/// The pin keeps its own page. `from` closes without asking, and no sidebar
/// draws it meanwhile: its page was leaving, which it has agreed to already.
pub fn hand_over(state: &State, from: BrowserTab, to: BrowserTab) -> Result<(), String> {
    let roles::Role::Pin(claim) = roles::of(state, from) else {
        return Err("That tab is no pin's.".into());
    };
    if claim.closing {
        return Err("That pin's tab is closing.".into());
    }
    if tabs::split_of(from).is_some() {
        return Err("Only a tab pin's tab can hand it over.".into());
    }
    roles::claim(state, to, claim.pin, claim.side).map_err(|error| error.to_string())?;
    close_left(state, from);
    Ok(())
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

/// Takes every side of open pin `id` in `browser`'s window that is away from
/// its saved page back to that page.
pub fn back_all(state: &State, browser: &Browser, id: PinId) -> Result<(), String> {
    let open = open_pin(state, browser, id).ok_or("That pin is not open.")?;
    for (side, away) in open.away.iter().enumerate() {
        if *away {
            back(state, browser, id, side)?;
        }
    }
    Ok(())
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

/// `tab`'s page, as it is now.
pub fn page_of(tab: BrowserTab) -> PinPage {
    PinPage {
        url: tab.url(),
        title: tab.title(),
        favicon: tab.favicon_png(),
    }
}

fn page_for(tab: BrowserTab, captured: &HashMap<BrowserTab, PinPage>) -> PinPage {
    merge_page(page_of(tab), captured.get(&tab))
}

// Preserves the source tab's captured title and favicon when a cross-profile
// drop recreated `tab` before the new page finished loading.
fn merge_page(live: PinPage, captured: Option<&PinPage>) -> PinPage {
    let Some(captured) = captured else {
        return live;
    };
    PinPage {
        url: if live.url.is_empty() {
            captured.url.clone()
        } else {
            live.url
        },
        title: if !captured.title.is_empty() {
            captured.title.clone()
        } else {
            live.title
        },
        favicon: live.favicon.or_else(|| captured.favicon.clone()),
    }
}
#[cfg(test)]
mod tests;
