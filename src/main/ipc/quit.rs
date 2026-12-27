// The dialog a window's page shows before a quit (components/window/quit-dialog.tsx),
// and its answer. quit_warning.rs decides when it asks.
// src/renderer/ipc/quit.ts is the page's side.

use serde::Serialize;
use wren::{MainThread, WebView};

use super::WindowRef;
use crate::quit_warning::{self, Answer};
use crate::windows::BrowserWindow;

/// The dialog as the page shows it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Shown {
    /// It offers Always Quit, which turns the warning off: not when policy
    /// sets it.
    always_quit: bool,
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    let weak = window.clone();
    let _ = web_view.handle("quit.answer", move |answer: Answer| {
        quit_warning::answer(&*weak.state()?, mt, weak.id, answer)
    });
}

/// Has the page ask whether to quit, offering Always Quit if `always_quit`.
pub fn send_show_quit(window: &BrowserWindow, always_quit: bool) {
    let _ = window
        .page
        .web_view
        .send("quit.show", &Shown { always_quit });
}

/// Has the page ask no longer.
pub fn send_hide_quit(window: &BrowserWindow) {
    let _ = window.page.web_view.send("quit.hide", &());
}
