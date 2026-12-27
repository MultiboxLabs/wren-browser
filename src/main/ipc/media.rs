// IPC transport for the sidebar's media player. Playback tracking, artwork
// caching and tab controls live in `features/tabs/media.rs`.

use wren::{Change, MainThread, WebView};

use super::browser::window_tab;
use super::contract::{contract, on, send};
use super::{WindowRef, with_window};
use crate::app::State;
use crate::features::tabs::media::{self, Action, Media};
use crate::features::windows::BrowserWindow;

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

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    on(web_view, window, |page, _: GetMedia| {
        with_window(page, |window| Ok(media::list(&*page.state()?, window)))
    });

    on(web_view, window, move |page, asked: ControlMedia| {
        with_window(page, |window| {
            let tab = window_tab(mt, window, asked.tab)?;
            media::control(tab, asked.action)
        })
    });

    on(web_view, window, move |page, asked: SeekMedia| {
        with_window(page, |window| {
            let tab = window_tab(mt, window, asked.tab)?;
            media::seek(tab, asked.to)
        })
    });

    on(web_view, window, move |page, asked: ShowMedia| {
        with_window(page, |window| {
            let tab = window_tab(mt, window, asked.tab)?;
            media::show(&*page.state()?, window.id, tab)
        })
    });
}

/// Sends updated media state to `window`'s page when `changes` affected any
/// media-playing tab.
pub fn send_media_changes(state: &State, window: &BrowserWindow, changes: &[Change]) {
    if let Some(list) = media::changes(state, window, changes) {
        send::<MediaState>(&window.page.web_view, &list);
    }
}
