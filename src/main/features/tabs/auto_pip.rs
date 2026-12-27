// Picture in Picture for a tab out of sight. A page left with a video being
// watched in it, for another tab or space or as other windows cover much of
// its own, plays the video in Picture in Picture, and takes it back once it is
// seen again. Wren Components says which pages have one, and how each is
// (extensions/bridge.rs): it sees the video, and Chromium lets only the app
// enter for a page nobody is clicking in.
//
// Chromium hides a page only once its window is wholly covered, and a moment
// late, so the app measures the window itself, each time a page of one not in
// use says how it is.
//
// A video the person put in Picture in Picture is theirs: it is neither
// replaced by another tab's nor taken back.

use std::cell::{RefCell, RefMut};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use serde::Deserialize;
use serde_json::{Value, json};
use wren::{BrowserTab, Change, MainThread, MediaActions, NativePort, TabAlerts, TabFields};

use crate::app::State;
use crate::features::windows::BrowserWindow;

/// How much of a window is covered as its video goes in Picture in Picture,
/// and as it comes back. The gap keeps a window dragged past from sending it
/// in and out.
const COVERED: f64 = 0.65;
const UNCOVERED: f64 = 0.45;

/// The tabs out of sight that have a video, those whose video Wren put in
/// Picture in Picture, and the Wren Components ports watching each tab.
#[derive(Default)]
pub(crate) struct AutoPip {
    out_of_sight: RefCell<HashSet<BrowserTab>>,
    entries: RefCell<HashMap<BrowserTab, Entry>>,
    // Active Wren Components ports by native port -> extension tab ID.
    ports: RefCell<HashMap<NativePort, i32>>,
}

/// What a page with a video says of itself.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Report {
    /// Chromium has hidden it.
    hidden: bool,
    /// A video is being watched in it.
    watched: bool,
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

/// Accepts a Wren Components native port whose handshake names a tab with a
/// watched video (`{ "watched": <extension_tab_id> }`).
pub fn accept_port(state: &State, mt: MainThread, port: NativePort, message: &Value) -> bool {
    let Some(extension_tab) = message
        .get("watched")
        .and_then(Value::as_i64)
        .and_then(|id| i32::try_from(id).ok())
    else {
        return false;
    };
    let Some(tab) = BrowserTab::from_extension_tab_id(mt, extension_tab) else {
        return false;
    };
    state
        .tabs
        .auto_pip
        .ports
        .borrow_mut()
        .insert(port, extension_tab);
    opened(state, tab);
    true
}

/// Handles a visibility/playback report on a watched-video port. Returns
/// `false` if the message is malformed and the port should be closed.
pub fn receive_port(state: &State, mt: MainThread, port: NativePort, message: Value) -> bool {
    let Some(extension_tab) = state.tabs.auto_pip.ports.borrow().get(&port).copied() else {
        return false;
    };
    let Ok(report) = serde_json::from_value(message) else {
        return false;
    };
    // None as the tab closes, before its port does.
    if let Some(tab) = BrowserTab::from_extension_tab_id(mt, extension_tab) {
        reported(state, tab, report);
    }
    true
}

/// Forgets a closed watched-video port and exits Auto-PiP if no other frame in
/// its tab still watches a video.
pub fn close_port(state: &State, mt: MainThread, port: NativePort) {
    let mut ports = state.tabs.auto_pip.ports.borrow_mut();
    let closed = ports.remove(&port);
    // Each of a tab's frames with a video has a port of its own.
    let is_last = !ports.values().any(|id| Some(*id) == closed);
    drop(ports);
    if let Some(extension_tab) = closed
        && is_last
        && let Some(tab) = BrowserTab::from_extension_tab_id(mt, extension_tab)
    {
        seen(state, tab);
    }
}

/// A page of `tab` with a video being watched is heard from now on. It is told
/// whether its window is in use, to go on saying how it is while it isn't.
fn opened(state: &State, tab: BrowserTab) {
    // Its last video never entered, and this one is not to leave for it.
    entries(state).retain(|each, entry| *each != tab || *entry != Entry::SeenTooSoon);
    let in_use = window_of(state, tab).is_some_and(|window| window.page.is_active());
    tell_window_in_use(state, tab, in_use);
}

/// `window` came into use or went out of it, so what covers it may have
/// changed: its pages are told, and each says at once how it is.
pub fn window_use_changed(state: &State, mt: MainThread, window: &BrowserWindow) {
    let in_use = window.page.is_active();
    for tab in watched_tabs(state, mt) {
        if window_of(state, tab).is_some_and(|its| its.id == window.id) {
            tell_window_in_use(state, tab, in_use);
        }
    }
}

fn watched_tabs(state: &State, mt: MainThread) -> HashSet<BrowserTab> {
    state
        .tabs
        .auto_pip
        .ports
        .borrow()
        .values()
        .filter_map(|extension_tab| BrowserTab::from_extension_tab_id(mt, *extension_tab))
        .collect()
}

fn tell_window_in_use(state: &State, tab: BrowserTab, in_use: bool) {
    let Some(extension_tab) = tab.extension_tab_id() else {
        return;
    };
    let message = json!({ "windowInUse": in_use }).to_string();
    let ports: Vec<NativePort> = state
        .tabs
        .auto_pip
        .ports
        .borrow()
        .iter()
        .filter(|(_, id)| **id == extension_tab)
        .map(|(port, _)| *port)
        .collect();
    for port in ports {
        if let Err(error) = port.send(&message) {
            eprintln!("Wren could not send a page a message: {error:?}");
        }
    }
}

/// A page of `tab` says how it is, and the tab is followed out of sight and
/// back. Only going counts, not being so: a video the person takes out of
/// Picture in Picture meanwhile stays out.
fn reported(state: &State, tab: BrowserTab, report: Report) {
    let was_out = out_of_sight(state).contains(&tab);
    let is_out = report.hidden || is_out_of_sight(was_out, covered(state, tab));
    if is_out == was_out {
        return;
    }
    if !is_out {
        seen(state, tab);
        return;
    }
    out_of_sight(state).insert(tab);
    if report.watched {
        put_in(state, tab);
    }
}

/// `tab` is seen again, or has no page with a video any more: a video Wren put
/// in Picture in Picture goes back in the page.
pub fn seen(state: &State, tab: BrowserTab) {
    out_of_sight(state).remove(&tab);
    let entry = entries(state).remove(&tab);
    match entry {
        Some(Entry::Playing) => exit(tab),
        Some(_) => {
            entries(state).insert(tab, Entry::SeenTooSoon);
        }
        None => {}
    }
}

fn is_out_of_sight(was_out: bool, covered: f64) -> bool {
    covered >= if was_out { UNCOVERED } else { COVERED }
}

// How much of the tab's window is covered. The window in use is in front, so
// it isn't measured, nor is one on no screen, whose pages are hidden.
fn covered(state: &State, tab: BrowserTab) -> f64 {
    window_of(state, tab)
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

/// Forgets the tabs that have closed.
pub fn forget_closed(state: &State) {
    entries(state).retain(|tab, _| tab.state().is_ok());
    out_of_sight(state).retain(|tab| tab.state().is_ok());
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

fn window_of(state: &State, tab: BrowserTab) -> Option<Rc<BrowserWindow>> {
    state.windows.of(&tab.browser()?)
}

fn out_of_sight(state: &State) -> RefMut<'_, HashSet<BrowserTab>> {
    state.tabs.auto_pip.out_of_sight.borrow_mut()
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
    fn a_window_comes_back_less_covered_than_it_went_out_of_sight() {
        assert!(!is_out_of_sight(false, 0.64));
        assert!(is_out_of_sight(false, 0.65));
        assert!(is_out_of_sight(true, 0.45));
        assert!(!is_out_of_sight(true, 0.44));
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
