use serde::Deserialize;
use wren::{MainThread, WebView};

use super::{WindowRef, show_menu, with_window};
use crate::menus;
use crate::windows::BrowserWindow;

#[derive(Deserialize)]
struct MenuPoint {
    x: f64,
    y: f64,
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    // Opens the Windows app menu anchored at `(x, y)` in client logical DIPs.
    let weak = window.clone();
    let _ = web_view.handle("menu.showAppMenu", move |at: MenuPoint| {
        with_window(&weak, |found| {
            let state = weak.state()?;
            let browser = found.browser();
            let items = menus::app_menu(&state, browser.as_ref());
            let state_done = state.clone();
            let browser_done = browser.clone();
            if let Err(error) = show_menu(
                &state,
                mt,
                found,
                (at.x, at.y),
                &items,
                browser,
                move |chosen| {
                    if let Some(id) = chosen {
                        crate::app::run_menu_command(&state_done, mt, &id, browser_done);
                    }
                },
            ) {
                eprintln!("Wren showed no app menu: {error}");
            }
            Ok(())
        })
    });
}

/// Tells the page to show or hide the sidebar, as the main menu asks.
pub fn send_toggle_sidebar(window: &BrowserWindow) {
    let _ = window.page.web_view.send("sidebar.toggle", &());
}
