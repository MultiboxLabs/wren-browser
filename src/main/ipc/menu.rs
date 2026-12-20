use serde::Deserialize;
use wren::{MainThread, WebView};

use super::{WindowRef, with_window};
use crate::menus;
use crate::windows::BrowserWindow;

#[derive(Deserialize)]
struct MenuPoint {
    x: f64,
    y: f64,
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    // The main menu, as a popup at a point in the page, where there is no
    // menu bar (menus/main_menu/popup.rs).
    let weak = window.clone();
    let _ = web_view.handle("menu.showMainMenu", move |at: MenuPoint| {
        with_window(&weak, |found| {
            let state = weak.state()?;
            menus::main_menu::show_popup(&state, mt, found, (at.x, at.y))
        })
    });
}

/// Tells the page to show or hide the sidebar, as the main menu asks.
pub fn send_toggle_sidebar(window: &BrowserWindow) {
    let _ = window.page.web_view.send("sidebar.toggle", &());
}
