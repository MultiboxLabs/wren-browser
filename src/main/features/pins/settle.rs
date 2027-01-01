// Keeping the pins' tabs right as Chromium changes them (open.rs): a pin's
// tab closes, is unpinned, leaves its split or comes to a Browser that does
// not show its pin, or comes back with Reopen Closed Tab; a split pin's
// sides swap, or its layout or ratio changes; a pin's tab is shown.

use std::rc::Rc;
use std::time::UNIX_EPOCH;

use wren::{Browser, BrowserTab, Change, ChangeKind, Error, SplitLayout, TabFields, TabSplit};

use super::open::{self, Kept, Opening};
use super::{is_away, keep_warm, pin_for};
use crate::app::State;
use crate::db::{PinId, PinKind, PinRow};
use crate::features::tabs;
use crate::features::tabs::roles::{self, Role};
use crate::features::windows::Place;

/// Settles the Browser's pins after `change`, one of its tabs' changes,
/// and answers whether any tab's role changed with it, so that the page is
/// told its tabs again. A change of one tab that leaves its pinning and its
/// split as they were only keeps that tab's look. Any other settles them
/// all:
/// - a claim holds only for a pin that the Browser's place shows, that no
///   other Browser of its window has open, and whose tabs are all open,
///   pinned and, for a split pin, one split. The tabs of one that fails are
///   tabs of the list again, and never closed;
/// - a split pin whose tabs are no longer a split becomes a tab pin of the
///   one it keeps (its first, while both are open), and the other is a tab
///   of the list, unless the pin's tabs are closing (`Claim::closing`);
/// - a tab Chromium has pinned that is a tab of the list by its role takes
///   its claim again, if it was a pin's tab before it closed, its Browser's
///   place still shows that pin, and its window has the pin open nowhere,
///   or else is unpinned;
/// - while a pin's tab is on the pin's page, the pin keeps its title and
///   favicon;
/// - a split pin keeps its split's order, layout and ratio;
/// - a pin keeps when its tabs were last active, as its last use;
/// - a favourite kept warm that is left with no tab gets another (keep_warm.rs).
pub fn settle(state: &Rc<State>, browser: &Browser, change: &Change) -> bool {
    let structure = TabFields::PINNED | TabFields::SPLIT;
    if change.kind == ChangeKind::Tab && !change.tab_fields.intersects(structure) {
        // Often, as a chat's title counts its messages, so the pages are told
        // it alone, without reading every pin again.
        if change.tab_fields.intersects(look_fields())
            && let Some(tab) = change.tab
            && let Role::Pin(claim) = roles::of(state, tab)
            && keep_look(state, claim.pin, claim.side, tab, change)
        {
            crate::ipc::broadcast_pin_look(state, claim.pin, claim.side);
        }
        return false;
    }
    let pinned: Vec<BrowserTab> = tabs::all(browser)
        .into_iter()
        .filter(|tab| tab.state().is_ok_and(|state| state.pinned))
        .collect();
    let window = state.windows.of(browser);
    let place = window.and_then(|window| window.place_of(browser));
    let mut changed = false;
    let mut kept_pins = false;
    // The pins whose last use alone changed, and when it was.
    let mut used: Vec<(PinId, i64)> = Vec::new();
    let openings = open::openings(state, browser);
    // A second tab that claims a side another has is no pin's.
    for (tab, claim) in roles::claims(state, browser) {
        let found = openings.iter().find(|each| each.pin == claim.pin);
        if !found.is_some_and(|opening| opening.sides.contains(&Some(tab))) {
            changed = true;
            roles::release(state, tab);
        }
    }
    for opening in openings {
        let Some((shown, expected_sides)) = open::read_kept(state, opening.pin, |kept| {
            (
                is_shown(kept, browser, place.as_ref()),
                kept.pages.len().max(1),
            )
        }) else {
            continue;
        };
        if !shown || is_open_elsewhere(state, browser, opening.pin) {
            changed = true;
            for tab in opening.tabs() {
                roles::release(state, tab);
            }
            continue;
        }
        let found: Vec<Option<BrowserTab>> = opening
            .sides
            .iter()
            .map(|tab| tab.filter(|tab| pinned.contains(tab)))
            .collect();
        let Some(whole) = whole(&found, expected_sides) else {
            changed = true;
            end_broken(state, &opening, &found, expected_sides);
            continue;
        };
        for (side, tab) in whole.iter().enumerate() {
            kept_pins |= keep_look(state, opening.pin, side, *tab, change);
        }
        // After its look, which is kept by side as the pin has them.
        if keep_split(state, browser, opening.pin, &whole) {
            changed = true;
            kept_pins = true;
        }
        if let Some(at) = keep_active(state, opening.pin, &whole) {
            used.push((opening.pin, at));
        }
    }
    for tab in pinned {
        if roles::of(state, tab) == Role::Listed {
            changed = true;
            relink(state, browser, place.as_ref(), tab);
        }
    }
    open::forget_unopened(state);
    keep_warm::check_soon(state, browser);
    // A pin's last use changes as its tab is switched to or from, which is
    // often, so the pages are told it alone, without reading every pin
    // again; unless they read them all for another change.
    if kept_pins {
        crate::ipc::broadcast_pins(state);
    } else {
        for (pin, at) in used {
            crate::ipc::broadcast_pin_used(state, pin, at);
        }
    }
    changed
}

// Whether the Browser, a window's for `place`, shows the pin that keeps
// `kept`. A pin whose owner is not known, or a Browser no window shows, is
// let be.
fn is_shown(kept: &Kept, browser: &Browser, place: Option<&Place>) -> bool {
    match (&kept.owner, place) {
        (Some(owner), Some(place)) => owner.is_shown_in(browser, place),
        _ => true,
    }
}

// Whether another Browser of `browser`'s window has the pin open, its tabs
// not closing. A window has one opening of a pin (`open::opening_near`), so
// the one settled second is let go: nothing in the app makes two.
fn is_open_elsewhere(state: &State, browser: &Browser, pin: PinId) -> bool {
    let Some(window) = state.windows.of(browser) else {
        return false;
    };
    roles::claims_of(state, pin)
        .into_iter()
        .any(|(tab, claim)| {
            !claim.closing
                && tab
                    .browser()
                    .is_some_and(|other| other != *browser && window.has_browser(&other))
        })
}

// A pin's tabs, if they match `expected_sides`, are all open and pinned, and
// a split pin's two are still one split.
fn whole(found: &[Option<BrowserTab>], expected_sides: usize) -> Option<Vec<BrowserTab>> {
    if found.len() != expected_sides {
        return None;
    }
    match found {
        [Some(tab)] => Some(vec![*tab]),
        [Some(first), Some(second)] => {
            let split = tabs::split_of(*first)?;
            (Some(split) == tabs::split_of(*second)).then(|| vec![*first, *second])
        }
        _ => None,
    }
}

// Ends an opening whose tabs are no longer whole: those `found` are still
// open and pinned. A split pin with a tab left keeps that one, unless its
// tabs are closing: then it waits for the one left to go too. Otherwise
// its tabs that are still open are tabs of the list.
fn end_broken(
    state: &State,
    opening: &Opening,
    found: &[Option<BrowserTab>],
    expected_sides: usize,
) {
    let left = found.iter().position(Option::is_some);
    match (left, expected_sides) {
        (Some(_), _) if opening.closing => {}
        (Some(side), 2) if side < 2 => keep_side(state, opening, side),
        _ => {
            for tab in opening.tabs() {
                roles::release(state, tab);
            }
        }
    }
}

// A split pin keeps the tab on `side` alone: it becomes a tab pin of that
// page, and every other side's tab in every Browser is released to the list.
fn keep_side(state: &State, opening: &Opening, side: usize) {
    if let Err(error) = open::split_to_tab(state, opening.pin, side) {
        eprintln!("Wren could not keep a split pin's tab: {error}");
        for tab in opening.tabs() {
            roles::release(state, tab);
        }
        return;
    }
    crate::ipc::broadcast_pins(state);
}

// The fields of a tab that `keep_look` reads: a change to any other, such as
// its load's progress or the link under the pointer, leaves the pin's look.
fn look_fields() -> TabFields {
    TabFields::TITLE | TabFields::URL | TabFields::FAVICON | TabFields::SHOWS_LOADING
}

// While `tab` is on its pin's page, keeps the page's title and favicon as
// the tab shows them now, after `change`. Whether they changed. This runs for
// every open pin as any tab comes, goes or is shown, and Chromium encodes a
// favicon each time it is read, so it is read only if it may have changed.
fn keep_look(state: &State, pin: PinId, side: usize, tab: BrowserTab, change: &Change) -> bool {
    let (url, title) = (tab.url(), tab.title());
    if title.is_empty() || tab.state().is_ok_and(|state| state.shows_loading) {
        return false;
    }
    // Whether the tab is on the page, and whether the pin has its title, and a favicon.
    let kept = open::read_kept(state, pin, |kept| {
        let page = kept.pages.get(side)?;
        let on_page = !is_away(&page.url, &url);
        Some((on_page, page.title == title, page.favicon.is_some()))
    });
    let Some((true, same_title, has_favicon)) = kept.flatten() else {
        return false;
    };
    // A tab has none until Chromium has fetched it, after its page has loaded:
    // until then, the pin keeps the one it had.
    let favicon = (!has_favicon || may_change_favicon(change, tab))
        .then(|| tab.favicon_png())
        .flatten()
        .filter(|png| !open::has_favicon(state, pin, side, png));
    if same_title && favicon.is_none() {
        return false;
    }
    if let Err(error) = open::set_look(state, pin, side, title, favicon) {
        eprintln!("Wren could not keep a pin's look: {error}");
        return false;
    }
    true
}

// Whether `change` may leave `tab`'s pin with another favicon to keep: a new
// one, or one that came while the tab was away from the pin's page or loading,
// and so was not kept.
fn may_change_favicon(change: &Change, tab: BrowserTab) -> bool {
    let fields = TabFields::FAVICON | TabFields::URL | TabFields::SHOWS_LOADING;
    change.tab == Some(tab) && change.tab_fields.intersects(fields)
}

// Keeps a whole split pin's split as the pin's, as the user swaps its sides,
// changes its layout or lets go of its divider. Whether it changed. The
// pin's tabs in other Browsers are made a split alike, so each has its
// sides in the pin's order.
fn keep_split(state: &State, browser: &Browser, pin: PinId, whole: &[BrowserTab]) -> bool {
    let [first, second] = whole else {
        return false;
    };
    let Some(kept) = open::read_kept(state, pin, |kept| kept.split).flatten() else {
        return false;
    };
    let Some(split) =
        tabs::split_of(*first).filter(|split| !tabs::divider::is_dragged(state, *split))
    else {
        return false;
    };
    let Ok(now) = split.state() else {
        return false;
    };
    let swapped = now.first == Some(*second);
    if !swapped && (now.layout, now.ratio) == kept {
        return false;
    }
    if let Err(error) = open::set_split(state, pin, now.layout, now.ratio, swapped) {
        eprintln!("Wren could not keep a split pin's split: {error}");
        return false;
    }
    // Each other Browser's, once: both its tabs are in the one split.
    let mut arranged: Vec<TabSplit> = Vec::new();
    for (tab, _) in roles::claims_of(state, pin) {
        let elsewhere = tab.browser().is_some_and(|other| other != *browser);
        let Some(split) =
            tabs::split_of(tab).filter(|split| elsewhere && !arranged.contains(split))
        else {
            continue;
        };
        arranged.push(split);
        if let Err(error) = arrange(split, swapped, now.layout, now.ratio) {
            eprintln!("Wren could not change a split pin's tabs: {error:?}");
        }
    }
    true
}

// Swaps a split's sides if `swapped`, and gives it `layout` and `ratio`.
fn arrange(split: TabSplit, swapped: bool, layout: SplitLayout, ratio: f64) -> Result<(), Error> {
    if swapped {
        split.swap_tabs()?;
    }
    split.set_layout(layout)?;
    split.set_ratio(ratio, false)
}

// Keeps when a whole pin's tabs were last active, the latest of them, as
// its last use, in seconds since the epoch. That time, if it changed.
fn keep_active(state: &State, pin: PinId, whole: &[BrowserTab]) -> Option<i64> {
    let at = whole
        .iter()
        .filter_map(|tab| tabs::last_active(*tab).duration_since(UNIX_EPOCH).ok())
        .map(|since| since.as_secs() as i64)
        .max()?;
    if open::read_kept(state, pin, |kept| kept.last_active == Some(at)) == Some(true) {
        return None;
    }
    if let Err(error) = open::set_active(state, pin, at) {
        eprintln!("Wren could not keep when a pin was last used: {error}");
        return None;
    }
    Some(at)
}

// A tab Chromium has pinned that is a tab of the list by its role: it
// takes its claim again on the tab pin it was open for before it closed,
// if the Browser's place still shows that pin and the pin is open in no
// Browser of the window, which has one tab for it. Otherwise it stays a
// tab of the list, and is unpinned. A pin that has moved to another space
// since would be drawn in no sidebar of this one.
fn relink(state: &State, browser: &Browser, place: Option<&Place>, tab: BrowserTab) {
    let pin = roles::closed_pin(state, &tab.persistent_id())
        .filter(|pin| open::opening_near(state, browser, *pin).is_none())
        .and_then(|pin| pin_for(state, place?, pin).ok());
    let linked = match pin {
        Some(PinRow {
            id: pin,
            kind: PinKind::Tab(page),
            ..
        }) => open::link(state, browser, pin, vec![(tab, page)], None).is_ok(),
        _ => false,
    };
    if !linked {
        roles::release(state, tab);
    }
}
