// The question a window's page puts before tabs go to another profile, where
// they are made again without their history: a drop of tabs of the list, or a
// Mini Wren's page opened as a tab (components/window/profile-move-dialog.tsx).
// sidebar/items/crossing.rs decides when it asks, and has the move wait.

use wren::WebView;

use super::WindowRef;
use super::contract::{contract, on, send};
use crate::features::sidebar::items::{self, Crossing};
use crate::features::windows::BrowserWindow;

contract! {
    /// A move would make tabs again in another profile: it waits for `answer`.
    event Ask = "profileMove.ask" (Crossing);
    /// Answers what the page asks: true moves them, false leaves them.
    call AnswerMove = "profileMove.answer" { go: bool } -> ();
}

pub fn handle(web_view: &WebView, window: &WindowRef) {
    on(web_view, window, |page, answer: AnswerMove| {
        items::answer_crossing(&*page.state()?, page.id, answer.go)
    });
}

/// Has the page ask whether a move that makes `crossing` again goes.
pub fn send_profile_move_question(window: &BrowserWindow, crossing: &Crossing) {
    send::<Ask>(&window.page.web_view, crossing);
}
