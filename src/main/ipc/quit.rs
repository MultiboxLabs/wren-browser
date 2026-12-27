// The dialog a window's page shows before a quit (components/window/quit-dialog.tsx),
// and its answer. quit_warning.rs decides when it asks.

use serde::Serialize;
use ts_rs::TS;
use wren::{MainThread, WebView};

use super::WindowRef;
use super::contract::{contract, on, send};
use crate::features::quit_warning::{self, Answer};
use crate::features::windows::BrowserWindow;

contract! {
    /// ⌘Q warns, in this window's page; the quit waits for its answer. ⌘Q
    /// again quits without one.
    event Show = "quit.show" (Shown);
    /// ⌘Q again quits without the page's answer: the warning goes.
    event Hide = "quit.hide" (());
    /// Answers the warning this window's page shows.
    call AnswerQuit = "quit.answer" { answer: Answer } -> ();
}

/// The warning before quitting, as the page shows it.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "QuitShown")]
pub struct Shown {
    /// It offers Always Quit, which turns the warning off: not when policy
    /// sets it.
    always_quit: bool,
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    on(web_view, window, move |page, given: AnswerQuit| {
        quit_warning::answer(&*page.state()?, mt, page.id, given.answer)
    });
}

/// Has the page ask whether to quit, offering Always Quit if `always_quit`.
pub fn send_show_quit(window: &BrowserWindow, always_quit: bool) {
    send::<Show>(&window.page.web_view, &Shown { always_quit });
}

/// Has the page ask no longer.
pub fn send_hide_quit(window: &BrowserWindow) {
    send::<Hide>(&window.page.web_view, &());
}
