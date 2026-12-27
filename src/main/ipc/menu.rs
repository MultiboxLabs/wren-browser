use wren::{MainThread, WebView};

use super::contract::{contract, on_later_try, send};
use super::{WindowRef, with_window};
use crate::features::commands;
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
    // menus/main_menu/popup.rs lists its items.
    on_later_try(web_view, window, move |page, at: ShowMainMenu, answer| {
        with_window(page, |window| {
            let state = page.state()?;
            let browser = window.browser();
            let items = menus::main_menu::popup_items(&state, mt, browser.as_ref());
            let state_done = state.clone();
            let chosen_browser = browser.clone();
            let done = move |chosen: Option<String>| {
                answer.give(Ok(()));
                if let Some(id) = chosen {
                    commands::menu_command(&state_done, mt, &id, chosen_browser);
                }
            };
            super::show_menu(&state, mt, window, (at.x, at.y), &items, browser, done)
        })
    });
}

/// Tells the page to show or hide the sidebar, as the main menu asks.
pub fn send_toggle_sidebar(window: &BrowserWindow) {
    send::<ToggleSidebar>(&window.page.web_view, &());
}
