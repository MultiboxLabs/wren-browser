// Picture in Picture for a tab out of sight. A page left with a video being
// watched in it, for another tab or space or as other windows cover most of
// its own, plays the video in Picture in Picture, and takes it back once it is
// seen again. Wren Components says which pages have one, and how each is
// (extensions/bridge.rs): it sees the video, and Chromium lets only the app
// enter for a page nobody is clicking in.
//
// Chromium hides a page only once its window is wholly covered, and a moment
// late, so the app measures the window itself.
//
// A video the person put in Picture in Picture is theirs: it is neither
// replaced by another tab's nor taken back.

use std::cell::{RefCell, RefMut};
use std::collections::HashMap;

use serde::Deserialize;
use wren::{BrowserTab, Change, MediaActions, TabAlerts, TabFields};

use crate::app::State;
use crate::windows::BrowserWindow;

/// How much of a window is covered as its video goes in Picture in Picture,
/// and as it comes back. The gap keeps a window dragged past from sending it
/// in and out.
const COVERED: f64 = 0.8;
const UNCOVERED: f64 = 0.5;

/// The tabs with a page that has a video, and those whose video Wren put in
/// Picture in Picture.
#[derive(Default)]
pub(crate) struct AutoPip {
    pages: RefCell<HashMap<BrowserTab, Page>>,
    entries: RefCell<HashMap<BrowserTab, Entry>>,
}

/// What a page with a video says of itself.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Report {
    /// Chromium has hidden it.
    hidden: bool,
    /// A video is being watched in it.
    watched: bool,
}

#[derive(Clone, Copy)]
struct Page {
    // What it last said.
    report: Report,
    out_of_sight: bool,
}

// Chromium enters after the call that asks it to, and says so by the tab's
// alert.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Entry {
    Asked,
    Playing,
    // Seen again before its video was in Picture in Picture.
    SeenTooSoon,
}

/// A page of `tab` with a video says how it is, as it is hidden or shown and
/// twice a second.
pub fn reported(state: &State, tab: BrowserTab, report: Report) {
    pages(state)
        .entry(tab)
        .and_modify(|page| page.report = report)
        .or_insert(Page {
            report,
            out_of_sight: false,
        });
    look(state, tab);
}

/// `window` came into use or went out of it, so what covers it may have
/// changed: its tabs are looked at now, not as each page next says how it is.
pub fn window_use_changed(state: &State, window: &BrowserWindow) {
    let tabs: Vec<_> = pages(state).keys().copied().collect();
    for tab in tabs {
        if tab
            .browser()
            .is_some_and(|browser| window.has_browser(&browser))
        {
            look(state, tab);
        }
    }
}

/// `tab` has no page with a video any more.
pub fn gone(state: &State, tab: BrowserTab) {
    pages(state).remove(&tab);
    take_back(state, tab);
}

// Follows the tab out of sight and back. Only going counts, not being so: a
// video the person takes out of Picture in Picture meanwhile stays out.
fn look(state: &State, tab: BrowserTab) {
    let Some(page) = pages(state).get(&tab).copied() else {
        return;
    };
    let was_out = page.out_of_sight;
    let is_out = page.report.hidden || is_out_of_sight(was_out, covered(state, tab));
    if is_out == was_out {
        return;
    }
    pages(state).insert(
        tab,
        Page {
            out_of_sight: is_out,
            ..page
        },
    );
    if !is_out {
        take_back(state, tab);
    } else if page.report.watched {
        put_in(state, tab);
    }
}

fn is_out_of_sight(was_out: bool, covered: f64) -> bool {
    covered >= if was_out { UNCOVERED } else { COVERED }
}

// How much of the tab's window is covered. The window in use is in front, so
// it isn't measured, nor is one on no screen, whose pages are hidden.
fn covered(state: &State, tab: BrowserTab) -> f64 {
    tab.browser()
        .and_then(|browser| state.windows.of(&browser))
        .filter(|window| !window.page.is_active())
        .and_then(|window| window.page.covered())
        .unwrap_or(0.0)
}

// The video goes in Picture in Picture, if the setting is on and Chromium
// offers it.
fn put_in(state: &State, tab: BrowserTab) {
    let on = state
        .db
        .settings()
        .is_ok_and(|settings| settings.auto_picture_in_picture);
    if !on || is_playing(tab) || person_has_one(state) {
        return;
    }
    if tab
        .control_media(MediaActions::ENTER_PICTURE_IN_PICTURE)
        .is_ok()
    {
        entries(state).insert(tab, Entry::Asked);
    }
}

// A video Wren put in Picture in Picture goes back in the page.
fn take_back(state: &State, tab: BrowserTab) {
    let entry = entries(state).remove(&tab);
    match entry {
        Some(Entry::Playing) => exit(tab),
        Some(_) => {
            entries(state).insert(tab, Entry::SeenTooSoon);
        }
        None => {}
    }
}

/// Forgets the tabs that have closed.
pub fn forget_closed(state: &State) {
    entries(state).retain(|tab, _| tab.state().is_ok());
    pages(state).retain(|tab, _| tab.state().is_ok());
}

/// Follows a tab's video in and out of Picture in Picture, however it goes:
/// one the person closed is no longer Wren's to take back.
pub fn follow(state: &State, change: &Change) {
    let Some(tab) = change
        .tab
        .filter(|_| change.tab_fields.contains(TabFields::ALERTS))
    else {
        return;
    };
    let Some(entry) = entries(state).remove(&tab) else {
        return;
    };
    match next(entry, is_playing(tab)) {
        Next::Keep(entry) => {
            entries(state).insert(tab, entry);
        }
        Next::Exit => exit(tab),
        Next::Forget => {}
    }
}

#[derive(Debug, PartialEq)]
enum Next {
    Keep(Entry),
    Exit,
    Forget,
}

fn next(entry: Entry, playing: bool) -> Next {
    match (entry, playing) {
        (Entry::Asked | Entry::Playing, true) => Next::Keep(Entry::Playing),
        (Entry::SeenTooSoon, true) => Next::Exit,
        (Entry::Playing, false) => Next::Forget,
        // Another of its alerts changed first.
        (Entry::Asked | Entry::SeenTooSoon, false) => Next::Keep(entry),
    }
}

fn pages(state: &State) -> RefMut<'_, HashMap<BrowserTab, Page>> {
    state.tabs.auto_pip.pages.borrow_mut()
}

fn entries(state: &State) -> RefMut<'_, HashMap<BrowserTab, Entry>> {
    state.tabs.auto_pip.entries.borrow_mut()
}

fn exit(tab: BrowserTab) {
    // Refused if it left Picture in Picture meanwhile, which is what was
    // wanted.
    let _ = tab.control_media(MediaActions::EXIT_PICTURE_IN_PICTURE);
}

fn is_playing(tab: BrowserTab) -> bool {
    tab.state()
        .is_ok_and(|state| state.alerts.contains(TabAlerts::PICTURE_IN_PICTURE))
}

// Whether a video is in Picture in Picture that Wren did not put there.
// Chromium has one such window, so another tab's would take its place.
fn person_has_one(state: &State) -> bool {
    let entries = entries(state);
    state
        .windows
        .all()
        .iter()
        .flat_map(|window| window.browsers())
        .flat_map(|browser| super::all(&browser))
        .any(|tab| !entries.contains_key(&tab) && is_playing(tab))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_goes_out_of_sight_mostly_covered_and_comes_back_half_uncovered() {
        assert!(!is_out_of_sight(false, 0.79));
        assert!(is_out_of_sight(false, 0.8));
        assert!(is_out_of_sight(true, 0.5));
        assert!(!is_out_of_sight(true, 0.49));
    }

    #[test]
    fn a_video_seen_before_it_entered_goes_back_as_it_enters() {
        assert_eq!(next(Entry::Asked, true), Next::Keep(Entry::Playing));
        assert_eq!(next(Entry::SeenTooSoon, true), Next::Exit);
    }

    #[test]
    fn a_video_the_person_took_out_is_forgotten() {
        assert_eq!(next(Entry::Playing, false), Next::Forget);
    }

    #[test]
    fn another_alert_before_it_enters_changes_nothing() {
        for entry in [Entry::Asked, Entry::SeenTooSoon] {
            assert_eq!(next(entry, false), Next::Keep(entry));
        }
        assert_eq!(next(Entry::Playing, true), Next::Keep(Entry::Playing));
    }
}
