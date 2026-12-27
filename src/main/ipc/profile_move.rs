// The question a window's page puts before tabs go to another profile, where
// they are made again without their history ("profileMove.ask",
// components/window/profile-move-dialog.tsx), and its answer
// ("profileMove.answer"). sidebar/items/crossing.rs decides when it asks, and
// has the move wait. src/renderer/ipc/profile-move.ts is the page's side.

use wren::WebView;

use super::WindowRef;
use crate::sidebar::items::{self, Crossing};
use crate::windows::BrowserWindow;

pub fn handle(web_view: &WebView, window: &WindowRef) {
    let weak = window.clone();
    let _ = web_view.handle("profileMove.answer", move |go: bool| {
        items::answer_crossing(&*weak.state()?, weak.id, go)
    });
}

/// Has the page ask whether a move that makes `crossing` again goes.
pub fn send_profile_move_question(window: &BrowserWindow, crossing: &Crossing) {
    let _ = window.page.web_view.send("profileMove.ask", crossing);
}
