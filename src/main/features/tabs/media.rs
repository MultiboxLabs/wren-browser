// Tab media tracking and controls across a window's spaces: which tabs have
// playable media, their metadata/artwork/position, and controlling or seeking
// playback. Used by the sidebar's media player (ipc/media.rs) and reusable by
// shortcuts or menus.

use std::cell::RefCell;
use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use wren::{
    BrowserTab, Change, ChangeKind, MediaActions, MediaPlayback, TabAlerts, TabFields, TabInfo,
    TabMedia,
};

use crate::app::State;
use crate::features::windows::{self, BrowserWindow, WindowId};
use crate::pages::tab_images::TabImages;

/// Per-window set of tabs that currently have playable media.
#[derive(Default)]
pub struct WindowMedia(RefCell<HashSet<BrowserTab>>);

/// What a tab plays, or has paused.
#[derive(Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "TabMedia")]
pub struct Media {
    tab: i32,
    /// The page's title for it, or else the page's own.
    title: String,
    /// Empty if the page gives none.
    artist: String,
    /// Where it comes from, such as the site.
    source: String,
    /// The ID its artwork is served at (`artworkUrl`), if it has any.
    artwork: Option<String>,
    playing: bool,
    /// What the page lets a person do with it now.
    actions: Vec<Action>,
    /// Where it is, unless that isn't known or it has no end.
    position: Option<Position>,
    /// Its video is in Picture in Picture.
    picture_in_picture: bool,
}

/// Where a tab's media is as this is sent, in milliseconds. It moves on by
/// `rate` times the time since.
#[derive(Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "MediaPosition")]
pub struct Position {
    at: i64,
    duration: i64,
    rate: f64,
    /// It may be sought (`media.seek`).
    seekable: bool,
}

/// What a card asks of a tab's media.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "MediaAction")]
pub enum Action {
    Play,
    Pause,
    Stop,
    PreviousTrack,
    NextTrack,
}

impl Action {
    const ALL: [Action; 5] = [
        Action::Play,
        Action::Pause,
        Action::Stop,
        Action::PreviousTrack,
        Action::NextTrack,
    ];

    fn wren(self) -> MediaActions {
        match self {
            Action::Play => MediaActions::PLAY,
            Action::Pause => MediaActions::PAUSE,
            Action::Stop => MediaActions::STOP,
            Action::PreviousTrack => MediaActions::PREVIOUS_TRACK,
            Action::NextTrack => MediaActions::NEXT_TRACK,
        }
    }

    fn offered(actions: MediaActions) -> Vec<Action> {
        Action::ALL
            .into_iter()
            .filter(|action| actions.contains(action.wren()))
            .collect()
    }
}

/// Refreshes `window`'s tracked media tabs and returns every tab with media,
/// sorted by tab ID.
pub fn list(state: &State, window: &BrowserWindow) -> Vec<Media> {
    refresh(window);
    snapshot(state, window)
}

/// Runs playback `action` (play, pause, stop, next/previous track) on `tab`.
pub fn control(tab: BrowserTab, action: Action) -> Result<(), String> {
    tab.control_media(action.wren())
        .map_err(|error| error.to_string())
}

/// Seeks `tab`'s media to `to` milliseconds from the start.
pub fn seek(tab: BrowserTab, to: i64) -> Result<(), String> {
    tab.seek_media(to).map_err(|error| error.to_string())
}

/// Brings `tab` forward in `window_id`, switching to its space if needed.
pub fn show(state: &State, window_id: WindowId, tab: BrowserTab) -> Result<(), String> {
    windows::show_tab(state, window_id, tab)
}

/// Updates `window`'s tracked media tabs and artwork cache for `changes`,
/// returning the updated media list if anything changed for the page.
pub fn changes(state: &State, window: &BrowserWindow, batch: &[Change]) -> Option<Vec<Media>> {
    if window.is_mini_wren() {
        return None;
    }
    let mut changed = false;
    let mut listed = false;
    for change in batch {
        let ours = change
            .browser
            .as_ref()
            .is_some_and(|browser| window.has_browser(browser));
        if !ours {
            continue;
        }
        match (change.kind, change.tab) {
            (ChangeKind::Tabs, _) => listed = true,
            (ChangeKind::Tab, Some(tab)) => {
                changed |= tab_changed(&state.pages.artwork, window, tab, change.tab_fields);
            }
            _ => {}
        }
    }
    // Tabs opened, closed or moved between windows, or only another became
    // active, which changes nothing here.
    if listed {
        changed |= refresh(window);
    }
    changed.then(|| snapshot(state, window))
}

/// Tracks `tab` again for its changed `fields`. Whether what the page shows of
/// its media changed.
fn tab_changed(
    artwork: &TabImages,
    window: &BrowserWindow,
    tab: BrowserTab,
    fields: TabFields,
) -> bool {
    if fields.contains(TabFields::MEDIA_METADATA) {
        artwork.mark_stale(tab.id());
    }
    let mut media = window.media.0.borrow_mut();
    if !fields.contains(TabFields::MEDIA) {
        // An alert says that its video is in Picture in Picture.
        return fields.intersects(TabFields::MEDIA_METADATA | TabFields::ALERTS)
            && media.contains(&tab);
    }
    let had = media.remove(&tab);
    let has = has_media(tab) && media.insert(tab);
    if had && !has {
        artwork.forget(tab.id());
    }
    had || has
}

/// Tracks every tab of `window` that has media. Whether they are others than
/// before.
fn refresh(window: &BrowserWindow) -> bool {
    let tabs: HashSet<BrowserTab> = window
        .browsers()
        .iter()
        .flat_map(super::all)
        .filter(|tab| has_media(*tab))
        .collect();
    let mut media = window.media.0.borrow_mut();
    let changed = *media != tabs;
    *media = tabs;
    changed
}

fn has_media(tab: BrowserTab) -> bool {
    tab.state()
        .is_ok_and(|state| state.media.playback != MediaPlayback::None)
}

fn snapshot(state: &State, window: &BrowserWindow) -> Vec<Media> {
    let mut list: Vec<Media> = window
        .media
        .0
        .borrow()
        .iter()
        .filter_map(|tab| tab.info().ok())
        .map(|info| {
            let artwork = artwork(&state.pages.artwork, info.id);
            media_of(info, artwork)
        })
        .collect();
    list.sort_by_key(|media| media.tab);
    list
}

// The ID of the tab's artwork, read from Chromium only if the page changed it.
fn artwork(kept: &TabImages, tab: BrowserTab) -> Option<String> {
    match kept.of(tab.id()) {
        Some((name, true)) => Some(name),
        _ => tab.media_artwork_png().map(|png| kept.keep(tab.id(), png)),
    }
}

fn media_of(info: TabInfo, artwork: Option<String>) -> Media {
    let media = info.state.media;
    Media {
        tab: info.id.id(),
        title: info.media_title,
        artist: info.media_artist,
        source: info.media_source,
        artwork,
        playing: media.playback == MediaPlayback::Playing,
        actions: Action::offered(media.actions),
        position: position(&media),
        picture_in_picture: info.state.alerts.contains(TabAlerts::PICTURE_IN_PICTURE),
    }
}

fn position(media: &TabMedia) -> Option<Position> {
    (media.has_position && !media.live && media.duration_ms > 0).then(|| Position {
        at: media.position_ms,
        duration: media.duration_ms,
        rate: media.rate,
        seekable: media.actions.contains(MediaActions::SEEK_TO),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wren::MediaDevice;

    fn song() -> TabMedia {
        TabMedia {
            playback: MediaPlayback::Playing,
            actions: MediaActions::PAUSE | MediaActions::NEXT_TRACK | MediaActions::SEEK_TO,
            has_position: true,
            position_ms: 1_000,
            duration_ms: 60_000,
            rate: 1.0,
            live: false,
            microphone: MediaDevice::Unknown,
            camera: MediaDevice::Unknown,
        }
    }

    #[test]
    fn media_serializes_as_the_page_reads_it() {
        let media = Media {
            tab: 7,
            title: "Song".into(),
            artist: "Artist".into(),
            source: "example.com".into(),
            artwork: Some("7-0".into()),
            playing: true,
            actions: Action::offered(song().actions),
            position: position(&song()),
            picture_in_picture: false,
        };
        assert_eq!(
            serde_json::to_value(&media).unwrap(),
            json!({
                "tab": 7,
                "title": "Song",
                "artist": "Artist",
                "source": "example.com",
                "artwork": "7-0",
                "playing": true,
                "actions": ["pause", "nextTrack"],
                "position": { "at": 1000, "duration": 60000, "rate": 1.0, "seekable": true },
                "pictureInPicture": false
            })
        );
    }

    #[test]
    fn a_stream_with_no_end_or_no_known_place_has_no_position() {
        let live = TabMedia {
            live: true,
            ..song()
        };
        let unknown = TabMedia {
            has_position: false,
            ..song()
        };
        assert_eq!(position(&live), None);
        assert_eq!(position(&unknown), None);
    }
}
