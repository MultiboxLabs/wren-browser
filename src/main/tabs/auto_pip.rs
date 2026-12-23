// Picture in Picture for a tab out of sight. A page hidden with a video
// being watched in it, as its tab or space is left or its window covered,
// plays the video in Picture in Picture, and takes it back once it is seen
// again. Wren Components says which pages those are (extensions/bridge.rs):
// it sees the video, and Chromium lets only the app enter for a page nobody
// is clicking in.
//
// A video the person put in Picture in Picture is theirs: it is neither
// replaced by another tab's nor taken back.

use std::cell::{RefCell, RefMut};
use std::collections::HashMap;

use wren::{BrowserTab, Change, MediaActions, TabAlerts, TabFields};

use crate::app::State;

/// The tabs whose video Wren put in Picture in Picture.
#[derive(Default)]
pub(crate) struct AutoPip(RefCell<HashMap<BrowserTab, Entry>>);

// Chromium enters after the call that asks it to, and says so by the tab's
// alert.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Entry {
    Asked,
    Playing,
    // Seen again before its video was in Picture in Picture.
    SeenTooSoon,
}

/// `tab` went out of sight with a video being watched in it: the video goes
/// in Picture in Picture, if the setting is on and Chromium offers it.
pub fn left(state: &State, tab: BrowserTab) {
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

/// `tab` is seen again, or its page went: a video Wren put in Picture in
/// Picture goes back in the page.
pub fn seen(state: &State, tab: BrowserTab) {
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

fn entries(state: &State) -> RefMut<'_, HashMap<BrowserTab, Entry>> {
    state.tabs.auto_pip.0.borrow_mut()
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
