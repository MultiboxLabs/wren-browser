use wren::{MainThread, WebView};

use super::contract::{contract, on_later, send};
use super::{WindowRef, log_unshown, with_window};
use crate::features::windows::BrowserWindow;
use crate::menus;

contract! {
    /// The main menu's Toggle Sidebar (⌘S), which has the key while a tab has
    /// the keyboard too.
    event ToggleSidebar = "menu.toggleSidebar" (());
    /// The main menu, as a popup at a point in the page, where there is no
    /// menu bar. Answers once it closes.
    call ShowMainMenu = "menu.showMainMenu" { x: f64, y: f64 } -> ();
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    // menus/main_menu/popup.rs shows it.
    on_later(web_view, window, move |page, at: ShowMainMenu, answer| {
        log_unshown(with_window(page, |window| {
            menus::main_menu::show_popup(&page.state()?, mt, window, (at.x, at.y), move || {
                answer.give(Ok(()));
            })
        }));
    });
}

/// Tells the page to show or hide the sidebar, as the main menu asks.
pub fn send_toggle_sidebar(window: &BrowserWindow) {
    send::<ToggleSidebar>(&window.page.web_view, &());
}
