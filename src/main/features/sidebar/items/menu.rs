// What an item's menu is for, and what each of its commands does. The page
// names an item and the side of it that was pressed (ipc/items.rs); this
// finds it in the window (`Subject`), menus/item.rs builds its menu, and
// `choose` does what is chosen. Keeping a tab, or keeping it elsewhere, is
// a move like a drop's (`move_items`). Several rows marked together, of the
// list or of the pins, are one subject, and their menu acts on them all.

use std::rc::Rc;

use wren::{Browser, BrowserTab, MainThread, SplitLayout, TabGroup, TabGroupColor};

use super::{Destination, ItemRef, Target, move_items, tab_of};
use crate::app::State;
use crate::db::{PinId, PinKind, PinRow};
use crate::features::pins;
use crate::features::tabs;
use crate::features::windows::{Place, WindowId};
use crate::menus::item as command;

/// The item a menu is for, in the window it was asked in.
pub struct Subject {
    pub window: WindowId,
    /// The place the window is on, whose items it shows.
    pub place: Place,
    pub what: What,
}

pub enum What {
    /// A tab of the list, the one pressed of a split's two.
    Listed {
        browser: Browser,
        tab: BrowserTab,
        muted: bool,
        can_unload: bool,
        in_group: bool,
        other_groups: Vec<(String, String)>,
        split_layout: Option<SplitLayout>,
        can_split: bool,
        can_close_others: bool,
        can_close_below: bool,
    },
    /// A pinned tab or a favourite: its tabs in the window's Browser, in its
    /// pages' order, none if it is not open there; which of them are away
    /// from its pages; and the side pressed.
    Kept {
        pin: PinRow,
        favorite: bool,
        /// Each window keeps it open (pins/keep_warm.rs).
        kept_warm: bool,
        browser: Option<Browser>,
        tabs: Vec<BrowserTab>,
        away: Vec<usize>,
        side: usize,
        muted: Option<bool>,
        can_unload: bool,
        split_layout: Option<SplitLayout>,
    },
    Folder(PinRow),
    Group {
        browser: Browser,
        group: TabGroup,
        current_color: TabGroupColor,
    },
    /// Several rows of the list, marked together: one tab of each, which
    /// stands for its split, in the list's order.
    Marked {
        browser: Browser,
        tabs: Vec<BrowserTab>,
        other_groups: Vec<(String, String)>,
        can_unload: bool,
    },
    /// Several pinned tabs of the window's space, marked together, in the
    /// pins' order, and the space's folders, each by its ID and its name.
    MarkedPins {
        pins: Vec<PinId>,
        browser: Option<Browser>,
        folders: Vec<(PinId, String)>,
        has_open_pins: bool,
        can_unload: bool,
    },
}

impl Subject {
    /// The item the page names in `window`, pressed on `side`; or, if it is
    /// one of several rows marked there, all of them: `marked` names each,
    /// all tabs of the list or all pinned tabs.
    pub fn find(
        state: &State,
        mt: MainThread,
        window: WindowId,
        item: &ItemRef,
        side: usize,
        marked: &[ItemRef],
    ) -> Result<Subject, String> {
        let found = state.windows.get(window).ok_or("The window is closing.")?;
        let place = found.place().ok_or("The window is on no space.")?;
        let browser = found.browser();
        let shown = || browser.clone().ok_or("The window has no tabs.");
        let what = match item {
            ItemRef::Tab(_) if marked.len() > 1 => {
                let browser = shown()?;
                let tabs: Vec<BrowserTab> = marked
                    .iter()
                    .map(|marked| match marked {
                        ItemRef::Tab(id) => tab_of(mt, &browser, *id),
                        _ => Err("Only tabs of the list are marked with one.".into()),
                    })
                    .collect::<Result<_, _>>()?;
                if tabs.iter().any(|tab| !tabs::roles::is_listed(state, *tab)) {
                    return Err("Only tabs of the list are marked with one.".into());
                }
                let other_groups = other_groups(&browser, None);
                let can_unload = tabs::unload::can_unload(state, &tabs);
                What::Marked {
                    browser,
                    tabs,
                    other_groups,
                    can_unload,
                }
            }
            ItemRef::Pin(_) if marked.len() > 1 => {
                let Place::Space(space) = place else {
                    return Err("A window on a profile has no pins.".into());
                };
                let pins: Vec<PinId> = marked
                    .iter()
                    .map(|marked| match marked {
                        ItemRef::Pin(id) => pins::check_space_tab(state, space, *id),
                        _ => Err("Only pinned tabs are marked with one.".into()),
                    })
                    .collect::<Result<_, _>>()?;
                let folders = pins::folders_in_space(state, space)?;
                let open = browser
                    .as_ref()
                    .map(|browser| open_tabs(state, browser, &pins))
                    .unwrap_or_default();
                let can_unload = tabs::unload::can_unload(state, &open);
                What::MarkedPins {
                    pins,
                    browser,
                    folders,
                    has_open_pins: !open.is_empty(),
                    can_unload,
                }
            }
            ItemRef::Tab(id) => {
                let browser = shown()?;
                let tab = tab_of(mt, &browser, *id)?;
                let tab_state = tab.state().ok();
                let own = tab_state.as_ref().and_then(|state| state.group);
                let muted = tab_state.as_ref().is_some_and(|state| state.muted);
                let other_groups = other_groups(&browser, own);
                let split_layout = split_layout_of(tab);
                let can_split = tabs::can_split_with_active(state, &browser, tab);
                let can_close_others = !tabs::closes::others_for(state, &browser, tab).is_empty();
                let can_close_below = !tabs::closes::below_for(state, &browser, tab).is_empty();
                What::Listed {
                    browser,
                    tab,
                    muted,
                    can_unload: tabs::unload::can_unload(state, &[tab]),
                    in_group: own.is_some(),
                    other_groups,
                    split_layout,
                    can_split,
                    can_close_others,
                    can_close_below,
                }
            }
            ItemRef::Group(id) => {
                let browser = shown()?;
                let group = tabs::group(mt, &browser, id).ok_or("There is no such group.")?;
                let current_color = group.info().map_err(|error| error.to_string())?.color;
                What::Group {
                    browser,
                    group,
                    current_color,
                }
            }
            ItemRef::Pin(id) => {
                let (space, pin) = pins::find(state, *id)?;
                if matches!(pin.kind, PinKind::Folder { .. }) {
                    What::Folder(pin)
                } else {
                    // Wherever in the window its tabs are.
                    let open = browser
                        .as_ref()
                        .and_then(|browser| pins::open_pin(state, browser, *id));
                    let (tabs, away) = open.map_or_else(Default::default, |open| {
                        let away = (0..open.away.len()).filter(|side| open.away[*side]);
                        (open.tabs, away.collect())
                    });
                    let pressed = tabs.get(side).or(tabs.first()).copied();
                    let muted = pressed.map(|tab| tab.state().is_ok_and(|state| state.muted));
                    let can_unload = tabs::unload::can_unload(state, &tabs);
                    let split_layout = pressed.and_then(split_layout_of);
                    What::Kept {
                        pin,
                        favorite: space.is_none(),
                        kept_warm: pins::keep_warm::is_on(state, *id),
                        browser,
                        tabs,
                        away,
                        side,
                        muted,
                        can_unload,
                        split_layout,
                    }
                }
            }
        };
        Ok(Subject {
            window,
            place,
            what,
        })
    }

    /// The Browser the item's tabs are in.
    pub fn browser(&self) -> Result<&Browser, String> {
        let browser = match &self.what {
            What::Listed { browser, .. }
            | What::Group { browser, .. }
            | What::Marked { browser, .. } => Some(browser),
            What::Kept { browser, .. } | What::MarkedPins { browser, .. } => browser.as_ref(),
            What::Folder(_) => None,
        };
        browser.ok_or_else(|| "The window has no tabs.".into())
    }

    /// The Chromium tab that was pressed: a list's tab, or an open kept
    /// tab's on the side pressed.
    pub fn tab(&self) -> Option<BrowserTab> {
        match &self.what {
            What::Listed { tab, .. } => Some(*tab),
            What::Kept { tabs, side, .. } => tabs.get(*side).or(tabs.first()).copied(),
            What::Folder(_)
            | What::Group { .. }
            | What::Marked { .. }
            | What::MarkedPins { .. } => None,
        }
    }

    /// The sides of a kept tab that are away from its pages.
    pub fn away(&self) -> &[usize] {
        match &self.what {
            What::Kept { away, .. } => away,
            _ => &[],
        }
    }
}

/// Does `chosen` of `subject`'s menu, then calls `done` with the folder New
/// Folder made, for the page to name, or why it did nothing. A move counts
/// what it did (`move_items`). A space without a Browser gets one first to open a
/// pin in, so `done` may be called later. What is the page's to do is
/// nothing here: renaming, and asking before a folder is deleted.
pub fn choose(
    state: &Rc<State>,
    mt: MainThread,
    subject: Subject,
    chosen: &str,
    done: impl FnOnce(Result<Option<PinId>, String>) + 'static,
) {
    let keeping = match keeping(state, &subject.what, chosen) {
        Ok(keeping) => keeping,
        Err(error) => return done(Err(error)),
    };
    if let Some(Keeping {
        items,
        target,
        made,
    }) = keeping
    {
        let to = Destination {
            space: None,
            target,
        };
        return move_items(state, mt, subject.window, items, to, move |moved| {
            done(moved.map(|()| made));
        });
    }
    if let (What::Kept { pin, .. }, command::OPEN) = (&subject.what, chosen) {
        return match state.windows.get(subject.window) {
            Some(window) => pins::open_in(state, mt, &window, pin.id, |opened| {
                done(opened.map(|()| None));
            }),
            None => done(Err("The window is closing.".into())),
        };
    }
    done(act(state, mt, &subject, chosen));
}

// Does what is done at once, and answers the folder New Folder made.
fn act(
    state: &State,
    mt: MainThread,
    subject: &Subject,
    chosen: &str,
) -> Result<Option<PinId>, String> {
    // What acts on the Chromium tab pressed, a list's and a pin's alike.
    if let Some(tab) = subject.tab()
        && on_tab(state, tab, chosen)?
    {
        return Ok(None);
    }
    match &subject.what {
        What::Listed { browser, tab, .. } => on_listed(state, mt, browser, *tab, chosen)?,
        What::Kept { pin, side, .. } => return on_kept(state, subject, pin, *side, chosen),
        What::Folder(pin) => return on_pin(state, pin, chosen),
        What::Group { browser, group, .. } => on_group(state, mt, browser, *group, chosen)?,
        What::Marked { browser, tabs, .. } => on_marked(state, mt, browser, tabs, chosen)?,
        What::MarkedPins { pins, browser, .. } => {
            on_marked_pins(state, browser.as_ref(), pins, chosen)?;
        }
    }
    Ok(None)
}

// What a command that keeps an item, or keeps it elsewhere, moves, and
// where to: a move, as a drop is. Marked rows go together, in their order.
struct Keeping {
    items: Vec<ItemRef>,
    target: Target,
    /// The folder made for the items, which the page then names.
    made: Option<PinId>,
}

// The move `chosen` is, of `what`, if it is one: first among the space's
// pins, last among the favourites, or last in a folder, one of the space's
// or one made where the first of the marked pinned tabs is.
fn keeping(state: &State, what: &What, chosen: &str) -> Result<Option<Keeping>, String> {
    let tabs_of = |tabs: &[BrowserTab]| -> Vec<ItemRef> {
        tabs.iter().map(|tab| ItemRef::Tab(tab.id())).collect()
    };
    let pins_of =
        |pins: &[PinId]| -> Vec<ItemRef> { pins.iter().copied().map(ItemRef::Pin).collect() };
    let first_pinned = Target::Pinned {
        folder: None,
        index: Some(0),
    };
    let last_favorite = Target::Favorites { index: None };
    let last_in = |folder| Target::Pinned {
        folder: Some(folder),
        index: None,
    };
    let (items, target, made) = match (what, chosen) {
        (What::Listed { tab, .. }, command::PIN_TAB) => (tabs_of(&[*tab]), first_pinned, None),
        (What::Listed { tab, .. }, command::ADD_FAVORITE) => {
            (tabs_of(&[*tab]), last_favorite, None)
        }
        (What::Marked { tabs, .. }, command::PIN_TAB) => (tabs_of(tabs), first_pinned, None),
        (What::Marked { tabs, .. }, command::ADD_FAVORITE) => (tabs_of(tabs), last_favorite, None),
        (What::Kept { pin, .. }, command::TO_SPACE) => (pins_of(&[pin.id]), first_pinned, None),
        (What::Kept { pin, .. }, command::TO_FAVORITES) => {
            (pins_of(&[pin.id]), last_favorite, None)
        }
        (What::MarkedPins { pins, .. }, command::TO_FAVORITES) => {
            (pins_of(pins), last_favorite, None)
        }
        (What::MarkedPins { pins, .. }, command::NEW_FOLDER) => {
            let first = pins.first().ok_or("No pinned tab is marked.")?;
            let folder = pins::new_folder_beside(state, *first, 0)?;
            (pins_of(pins), last_in(folder), Some(folder))
        }
        (What::MarkedPins { pins, .. }, _) => {
            let folder = chosen.strip_prefix(command::JOIN_FOLDER);
            match folder.and_then(|id| id.parse().ok()) {
                Some(folder) => (pins_of(pins), last_in(folder), None),
                None => return Ok(None),
            }
        }
        _ => return Ok(None),
    };
    Ok(Some(Keeping {
        items,
        target,
        made,
    }))
}

// Whether `chosen` was one of these, done.
fn on_tab(state: &State, tab: BrowserTab, chosen: &str) -> Result<bool, String> {
    let done = match chosen {
        command::RELOAD => tabs::reload(tab),
        command::UNLOAD => tabs::unload::unload(state, &[tab]),
        command::MUTE => tabs::toggle_muted(tab),
        command::SWAP => tabs::splits::swap(tab),
        command::LAYOUT => tabs::splits::toggle_layout(tab),
        _ => return Ok(false),
    };
    done.map(|()| true).map_err(|error| error.to_string())
}

fn on_listed(
    state: &State,
    mt: MainThread,
    browser: &Browser,
    tab: BrowserTab,
    chosen: &str,
) -> Result<(), String> {
    // A split's two are one row: they join a group and leave it together,
    // which keeps the split, and other rows' tabs are the ones that close.
    let row = tabs::with_split(tab);
    let done = match chosen {
        command::COPY_LINK => tabs::copy_link(browser, tab),
        command::DUPLICATE => tabs::duplicate(state, tab),
        command::NEW_GROUP => tabs::new_group(state, mt, browser, &row).map(drop),
        command::LEAVE_GROUP => tabs::groups::ungroup(mt, &row),
        command::SPLIT => tabs::split_with_active(state, browser, tab, SplitLayout::SideBySide),
        command::UNSPLIT => tabs::unsplit(tab),
        command::CLOSE => {
            tabs::closes::try_close(state, &[tab], tabs::closes::CloseOptions::default());
            Ok(())
        }
        command::CLOSE_OTHERS => {
            tabs::closes::close_others(state, browser, tab);
            Ok(())
        }
        command::CLOSE_BELOW => {
            tabs::closes::close_below(state, browser, tab);
            Ok(())
        }
        _ => match chosen.strip_prefix(command::JOIN_GROUP) {
            Some(id) => match tabs::group(mt, browser, id) {
                Some(group) => tabs::groups::add(group, &row),
                None => Ok(()),
            },
            None => Ok(()),
        },
    };
    done.map_err(|error| error.to_string())
}

fn on_kept(
    state: &State,
    subject: &Subject,
    pin: &PinRow,
    side: usize,
    chosen: &str,
) -> Result<Option<PinId>, String> {
    match chosen {
        command::COPY_LINK => pins::copy_link(state, &subject.place, pin.id, side)?,
        command::GO_BACK => pins::back_all(state, subject.browser()?, pin.id)?,
        command::UPDATE_URL => pins::update_url(state, subject.browser()?, pin.id)?,
        command::CLOSE => pins::close(state, subject.browser()?, pin.id)?,
        command::REMOVE => pins::delete(state, pin.id)?,
        command::KEEP_WARM => pins::keep_warm::toggle(state, pin.id)?,
        _ => return on_pin(state, pin, chosen),
    }
    Ok(None)
}

// A folder made from a pinned tab's menu or a folder's: in a folder, last,
// and after a pinned tab.
fn on_pin(state: &State, pin: &PinRow, chosen: &str) -> Result<Option<PinId>, String> {
    if chosen != command::NEW_FOLDER {
        return Ok(None);
    }
    let made = match pin.kind {
        PinKind::Folder { .. } => pins::new_folder_in(state, pin.id)?,
        _ => pins::new_folder_beside(state, pin.id, 1)?,
    };
    Ok(Some(made))
}

fn on_group(
    state: &State,
    mt: MainThread,
    browser: &Browser,
    group: TabGroup,
    chosen: &str,
) -> Result<(), String> {
    let members = tabs::in_group(browser, group);
    let done = match chosen {
        command::NEW_TAB_IN_GROUP => tabs::groups::new_tab(state, mt, browser, group),
        command::UNGROUP => tabs::groups::ungroup(mt, &members),
        command::CLOSE_GROUP => {
            tabs::closes::try_close(state, &members, tabs::closes::CloseOptions::best_effort());
            Ok(())
        }
        _ => match chosen.strip_prefix(command::COLOR) {
            Some(at) => tabs::groups::set_color(group, at),
            None => Ok(()),
        },
    };
    done.map_err(|error| error.to_string())
}

// What is done to marked rows at once. Each row goes whole, a split's two
// together, which keeps the split. Close Tabs closes each tab on its own:
// a page that asks to stay keeps its tab, and the others close.
fn on_marked(
    state: &State,
    mt: MainThread,
    browser: &Browser,
    tabs: &[BrowserTab],
    chosen: &str,
) -> Result<(), String> {
    let all: Vec<BrowserTab> = tabs.iter().flat_map(|tab| tabs::with_split(*tab)).collect();
    let done = match chosen {
        command::NEW_GROUP => tabs::new_group(state, mt, browser, &all).map(drop),
        command::UNLOAD => tabs::unload::unload(state, tabs),
        command::CLOSE => {
            tabs::closes::try_close(state, &all, tabs::closes::CloseOptions::best_effort());
            Ok(())
        }
        _ => match chosen.strip_prefix(command::JOIN_GROUP) {
            Some(id) => match tabs::group(mt, browser, id) {
                Some(group) => tabs::groups::add(group, &all),
                None => Ok(()),
            },
            None => Ok(()),
        },
    };
    done.map_err(|error| error.to_string())
}

// The Browser's groups other than `own`, as `(id, label)` pairs for the menu.
fn other_groups(browser: &Browser, own: Option<TabGroup>) -> Vec<(String, String)> {
    tabs::groups::all(browser)
        .into_iter()
        .filter(|group| Some(*group) != own)
        .map(|group| (group.to_string(), tabs::groups::name(group)))
        .collect()
}

fn split_layout_of(tab: BrowserTab) -> Option<SplitLayout> {
    tabs::split_of(tab).and_then(|split| split.state().ok().map(|state| state.layout))
}

// The Chromium tabs of those of `pins` open in the Browser.
fn open_tabs(state: &State, browser: &Browser, pins: &[PinId]) -> Vec<BrowserTab> {
    pins::open_pins(state, browser)
        .into_iter()
        .filter(|open| pins.contains(&open.pin))
        .flat_map(|open| open.tabs)
        .collect()
}

// What is done to marked pinned tabs at once: their tabs unloaded, or
// closed, which leaves them unopened, or the pins removed.
fn on_marked_pins(
    state: &State,
    browser: Option<&Browser>,
    pins: &[PinId],
    chosen: &str,
) -> Result<(), String> {
    match (chosen, browser) {
        (command::UNLOAD, Some(browser)) => {
            tabs::unload::unload(state, &open_tabs(state, browser, pins))
                .map_err(|error| error.to_string())
        }
        (command::CLOSE, Some(browser)) => pins::close_many(state, browser, pins),
        (command::REMOVE, _) => pins::delete_many(state, pins),
        _ => Ok(()),
    }
}
