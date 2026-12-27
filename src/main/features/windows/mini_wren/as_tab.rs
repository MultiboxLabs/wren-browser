// Moving a Mini Wren's page to a tab of a tabbed window (⌘O, File's Open
// as Tab, or its toolbar's Open button), which comes forward on it. The Mini Wren's window closes with its Browser.

use std::rc::Rc;

use wren::{BrowserTab, MainThread, Profile};

use crate::app::State;
use crate::db::SpaceId;
use crate::features::sidebar::items;
use crate::features::spaces;
use crate::features::tabs;
use crate::features::windows::{self, BrowserWindow, Kind, Place, WindowId};

/// Moves the page of Mini Wren `id` to a new tab, at the top of the
/// list and in front (`tabs::bring_in`). The tab is in `space`, as the
/// user chose it, or else in the space the Mini Wren was opened from,
/// or the space of the tabbed window used last, or its profile's
/// most recent one, and that window comes forward on it. An
/// off-the-record page goes only to its profile's off-the-record
/// window. A window is opened if none shows the place. A page that goes
/// to another profile is made again there, once the Mini Wren's page
/// has asked the user (`items::ask_before_crossing`). The Mini Wren's
/// window closes with its Browser. Fails if `id` is no Mini Wren's, it
/// is on the New Tab page, which is no page to move, its page has gone,
/// or a private page is sent to another profile.
pub fn open_as_tab(
    state: &Rc<State>,
    mt: MainThread,
    id: WindowId,
    space: Option<SpaceId>,
) -> Result<(), String> {
    let window = state.windows.get(id).ok_or("The window is closing.")?;
    let opened_from = window
        .mini_wren()
        .ok_or("The window is no Mini Wren.")?
        .space;
    if window.is_on_new_tab_page() {
        return Err("The Mini Wren has no page to open as a tab.".into());
    }
    let tab = window
        .active_tab(state)
        .ok_or("The Mini Wren has no page.")?;
    let source = window.browser().ok_or("The Mini Wren has no page.")?;
    let profile = source.profile().ok_or("The Mini Wren has no page.")?;
    let place = match space {
        Some(space) => Place::Space(space),
        None => place_for_page(state, mt, &profile, opened_from),
    };
    windows::may_bring(state, &source, &place)?;
    let crossing = items::page_crossing(state, &source, &place)?;
    items::ask_before_crossing(state, id, crossing, {
        let state = state.clone();
        move |go| {
            if go {
                super::moved_to_tab(&state, id);
                bring_page(&state, mt, tab, place);
            }
        }
    });
    Ok(())
}

// Brings a Mini Wren's page, `tab`, to the top of `place`'s list in the
// window a tab for it goes to, opened if there is none, which comes
// forward on it.
fn bring_page(state: &Rc<State>, mt: MainThread, tab: BrowserTab, place: Place) {
    let target = window_for_tab(state, &place)
        .map(|window| window.id)
        .or_else(|| windows::open(state, mt, Some(place.clone())));
    let Some(target) = target else {
        return eprintln!("Wren opened no window for the Mini Wren's page.");
    };
    windows::with_browser_of(state, mt, target, place.clone(), {
        let state = state.clone();
        move |browser| {
            let browser = match browser {
                Ok(browser) => browser,
                Err(error) => {
                    return eprintln!("Wren found no Browser for the Mini Wren's page: {error}");
                }
            };
            let brought_state = state.clone();
            tabs::bring_in(&state, mt, &browser, &[tab], 0, move |brought| {
                let state = brought_state;
                if let Err(error) = brought {
                    return eprintln!(
                        "Wren could not move the Mini Wren's page to a tab: {error:?}"
                    );
                }
                windows::show_brought(&state, target, &place);
                if let Some(window) = state.windows.get(target) {
                    window.page.bring_forward();
                }
            });
        }
    });
}

// Where a Mini Wren's page becomes a tab: of `profile`, the space the
// Mini Wren was `opened_from`, that of the tabbed window used last, or the
// most recent, in that order; a profile with no space, or off the record,
// its own.
fn place_for_page(
    state: &State,
    mt: MainThread,
    profile: &Profile,
    opened_from: Option<SpaceId>,
) -> Place {
    let own = Place::of_profile(profile);
    if own.is_off_the_record() {
        return own;
    }
    let of_profile = |space: &SpaceId| spaces::is_of(state, *space, profile);
    opened_from
        .filter(of_profile)
        .or_else(|| {
            state
                .windows
                .last_used(Kind::Tabbed)?
                .space()
                .filter(of_profile)
        })
        .or_else(|| spaces::recent(state, mt, profile))
        .map_or(own, Place::Space)
}

// The window a tab for `place` goes to: a space's, the tabbed window used
// last if it shows spaces, or else the newest that does; a
// profile's, the newest window on it. Never one the user is closing,
// nor one on no space while the user makes one.
fn window_for_tab(state: &State, place: &Place) -> Option<Rc<BrowserWindow>> {
    state.windows.taking(|window| {
        !window.is_closing()
            && match place {
                Place::Space(_) => window.space().is_some(),
                Place::Profile { .. } => window.place().as_ref() == Some(place),
            }
    })
}
