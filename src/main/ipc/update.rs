// Settings shows each check and its result. Browser windows show an update
// card once there is something to download or install. Both can start the
// download or restart Wren.

use serde::Serialize;
use ts_rs::TS;
use wren::{MainThread, WebView};

use super::contract::{contract, on, send};
use super::page::PageRef;
use super::{WindowRef, broadcast};
use crate::app::State;
use crate::features::settings;
use crate::features::updates::{self, Shown, UpdateInfo};
use crate::features::windows::BrowserWindow;

contract! {
    /// Where the update is, for Settings.
    call GetInfo = "updates.info" {} -> UpdateInfo;
    event InfoChanged = "updates.infoChanged" (UpdateInfo);
    /// Checks for one now.
    call Check = "updates.check" {} -> ();
    /// Where the update is, as a window first reads it.
    call GetState = "updates.state" {} -> First;
    event Changed = "updates.changed" (Shown);
    /// Check for Updates… found an update: the card opens on it.
    event OpenCard = "updates.open" (());
    /// "available": downloads it.
    call Download = "updates.download" {} -> ();
    /// "ready": quits, installs it and opens the app again, keeping the
    /// session. A page may hold the quit back.
    call Restart = "updates.restart" {} -> ();
    /// Done with the version just installed: its card goes, in every window.
    call Dismiss = "updates.dismiss" {} -> ();
}

/// The update as the window's page first reads it.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "UpdateFirst")]
pub struct First {
    #[serde(flatten)]
    shown: Shown,
    /// The window opened with the app on a version just installed: it plays
    /// what it shows of it, once.
    sweep: bool,
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    on(web_view, window, |page, _: GetState| {
        let state = page.state()?;
        Ok(First {
            shown: updates::shown(&state),
            sweep: updates::take_sweep(&state, page.id),
        })
    });

    handle_actions(web_view, window, mt);

    on(web_view, window, |page, _: Dismiss| {
        let state = page.state()?;
        updates::dismiss(&state);
        Ok(())
    });
}

pub(super) fn handle_settings(web_view: &WebView, page: &impl PageRef, mt: MainThread) {
    handle_actions(web_view, page, mt);

    on(web_view, page, |page, _: GetInfo| {
        let state = page.app()?;
        Ok(updates::info(&state))
    });

    on(web_view, page, |page, _: Check| {
        let state = page.app()?;
        updates::check_now(&state);
        Ok(())
    });
}

fn handle_actions(web_view: &WebView, page: &impl PageRef, mt: MainThread) {
    on(web_view, page, |page, _: Download| {
        let state = page.app()?;
        updates::download(&state);
        Ok(())
    });

    // Quits, as Chrome's Relaunch does, and the updater installs the update
    // before it launches the app again (`updates::quit_committed`).
    on(web_view, page, move |_, _: Restart| {
        mt.relaunch();
        Ok(())
    });
}

/// Tells every window where the update is.
pub fn broadcast_update(state: &State) {
    if let Some(page) = settings::window::current(state) {
        send::<InfoChanged>(&page.web_view, &updates::info(state));
    }
    broadcast::<Changed>(state, &updates::shown(state));
}

/// Check for Updates… found an update: the window's card opens on it.
pub fn send_open_update(window: &BrowserWindow) {
    send::<OpenCard>(&window.page.web_view, &());
}
