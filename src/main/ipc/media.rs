// What the window's tabs play, for the sidebar's media player: the page asks
// for it once (`media.state`), and hears the whole list again as it changes.
// It is of every tab of the window's Browsers with something to play or pause;
// which of them has a card is the page's to say (src/renderer/state/media.ts).
// The calls that control one take any of the window's tabs, as a card may be
// for a tab of another space.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use wren::{
    BrowserTab, Change, ChangeKind, MainThread, MediaActions, MediaPlayback, TabAlerts, TabFields,
    TabInfo, TabMedia, WebView,
};

use super::browser::window_tab;
use super::contract::{contract, on, send};
use super::{WindowRef, with_window};
use crate::app::State;
use crate::features::windows::{self, BrowserWindow};
use crate::pages::tab_images::TabImages;

contract! {
    /// What every tab of the window plays or has paused, on screen or not.
    call GetMedia = "media.state" {} -> Vec<Media>;
    /// What they play changed: the whole list again.
    event MediaState = "media.state" (Vec<Media>);
    /// Asks for one of the media's `actions`; `onState` says what came of it.
    call ControlMedia = "media.control" { tab: i32, action: Action } -> ();
    /// Seeks to `to`, in whole milliseconds from the start.
    call SeekMedia = "media.seek" { tab: i32, to: i64 } -> ();
    /// Shows the tab, switching to its space if it is in another.
    call ShowMedia = "media.show" { tab: i32 } -> ();
}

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

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    on(web_view, window, |page, _: GetMedia| {
        with_window(page, |window| {
            note_tabs(window);
            Ok(list(&*page.state()?, window))
        })
    });

    on(web_view, window, move |page, asked: ControlMedia| {
        with_window(page, |window| {
            window_tab(mt, window, asked.tab)?
                .control_media(asked.action.wren())
                .map_err(|error| error.to_string())
        })
    });

    on(web_view, window, move |page, asked: SeekMedia| {
        with_window(page, |window| {
            window_tab(mt, window, asked.tab)?
                .seek_media(asked.to)
                .map_err(|error| error.to_string())
        })
    });

    on(web_view, window, move |page, asked: ShowMedia| {
        with_window(page, |window| {
            let tab = window_tab(mt, window, asked.tab)?;
            windows::show_tab(&*page.state()?, window.id, tab)
        })
    });
}

/// Tells the page what its tabs play, if `changes` changed that. The tabs that
/// play are kept (`Told::media`), so a change to any other tab asks Chromium of
/// that tab alone, and tells the page nothing.
pub fn send_media_changes(state: &State, window: &BrowserWindow, changes: &[Change]) {
    if window.is_mini_wren() {
        return;
    }
    let mut changed = false;
    let mut listed = false;
    for change in changes {
        if !change
            .browser
            .as_ref()
            .is_some_and(|browser| window.has_browser(browser))
        {
            continue;
        }
        match (change.kind, change.tab) {
            (ChangeKind::Tabs, _) => listed = true,
            (ChangeKind::Tab, Some(tab)) => {
                let fields = change.tab_fields;
                if fields.contains(TabFields::MEDIA_METADATA) {
                    state.pages.artwork.mark_stale(tab.id());
                }
                let mut media = window.told.media.borrow_mut();
                changed |= if fields.contains(TabFields::MEDIA) {
                    let had = media.remove(&tab);
                    let has = has_media(tab) && media.insert(tab);
                    had || has
                } else {
                    // An alert says that its video is in Picture in Picture.
                    fields.intersects(TabFields::MEDIA_METADATA | TabFields::ALERTS)
                        && media.contains(&tab)
                };
            }
            _ => {}
        }
    }
    // Tabs opened, closed or moved between windows, or only another became
    // active, which changes nothing here.
    if listed {
        changed |= note_tabs(window);
    }
    if changed {
        send::<MediaState>(&window.page.web_view, &list(state, window));
    }
}

// Notes the window's tabs with media among all it has now, and answers whether
// they are others than before.
fn note_tabs(window: &BrowserWindow) -> bool {
    let tabs: HashSet<BrowserTab> = window
        .browsers()
        .iter()
        .flat_map(crate::features::tabs::all)
        .filter(|tab| has_media(*tab))
        .collect();
    let mut media = window.told.media.borrow_mut();
    let changed = *media != tabs;
    *media = tabs;
    changed
}

fn has_media(tab: BrowserTab) -> bool {
    tab.state()
        .is_ok_and(|state| state.media.playback != MediaPlayback::None)
}

// What each of the tabs noted plays now.
fn list(state: &State, window: &BrowserWindow) -> Vec<Media> {
    let mut list: Vec<Media> = window
        .told
        .media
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
