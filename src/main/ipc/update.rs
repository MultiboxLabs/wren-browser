// Settings shows each check and its result. Browser windows show an update
// card once there is something to download or install. Both can start the
// download or restart Wren.

use serde::Serialize;
use wren::{MainThread, WebView};

use super::WindowRef;
use super::window::PageRef;
use crate::app::State;
use crate::settings;
use crate::updates::{Shown, UpdateInfo};
use crate::windows::BrowserWindow;

/// The update as the window's page first reads it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct First {
    #[serde(flatten)]
    shown: Shown,
    /// The window opened with the app on a version just installed: it plays
    /// what it shows of it, once.
    sweep: bool,
}

pub fn handle(web_view: &WebView, window: &WindowRef) {
    let weak = window.clone();
    let _ = web_view.handle("update.state", move |()| {
        let state = weak.state()?;
        Ok::<First, String>(First {
            shown: state.updates.shown(),
            sweep: state.updates.take_sweep(weak.id),
        })
    });

    handle_actions(web_view, window);

    let weak = window.clone();
    let _ = web_view.handle("update.dismiss", move |()| {
        let state = weak.state()?;
        state.updates.dismiss(&state);
        Ok::<(), String>(())
    });
}

pub(super) fn handle_settings(web_view: &WebView, page: &impl PageRef) {
    handle_actions(web_view, page);

    let weak = page.clone();
    let _ = web_view.handle("update.info", move |()| {
        Ok::<UpdateInfo, String>(weak.app()?.updates.info())
    });

    let weak = page.clone();
    let _ = web_view.handle("update.check", move |()| {
        weak.app()?.updates.check_now();
        Ok::<(), String>(())
    });
}

fn handle_actions(web_view: &WebView, page: &impl PageRef) {
    let weak = page.clone();
    let _ = web_view.handle("update.download", move |()| {
        let state = weak.app()?;
        state.updates.download(&state);
        Ok::<(), String>(())
    });

    // Quits, as Chrome's Relaunch does, and the updater installs the update
    // before it launches the app again (`Updates::quit_committed`). A page
    // may hold the quit back.
    let _ = web_view.handle("update.restart", move |()| {
        let mt = MainThread::get().ok_or("Not on the main thread.")?;
        mt.relaunch();
        Ok::<(), String>(())
    });
}

/// Tells every window where the update is.
pub fn broadcast_update(state: &State) {
    if let Some(page) = settings::window::current(state) {
        let _ = page
            .web_view
            .send("update.infoChanged", &state.updates.info());
    }
    let shown = state.updates.shown();
    for window in state.windows.all() {
        let _ = window.page.web_view.send("update.changed", &shown);
    }
}

/// Check for Updates… found an update: the window's card opens on it.
pub fn send_open_update(window: &BrowserWindow) {
    let _ = window.page.web_view.send("update.open", &());
}
