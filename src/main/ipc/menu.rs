use wren::{MainThread, WebView};

use super::{MenuPoint, WindowRef, asked};
use crate::menus;
use crate::windows::BrowserWindow;

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    // The main menu, as a popup at a point in the page, where there is no
    // menu bar (menus/main_menu/popup.rs). Answers as the menu closes. A
    // menu that is not shown drops the call, which fails it.
    let weak = window.clone();
    let _ = web_view.handle_call("menu.showMainMenu", move |call| {
        let Some((at, state, call)) = asked::<MenuPoint>(&weak, call) else {
            return;
        };
        let Some(window) = state.windows.get(weak.id) else {
            return;
        };
        let shown = menus::main_menu::show_popup(&state, mt, &window, (at.x, at.y), move || {
            let _ = call.answer(&());
        });
        if let Err(error) = shown {
            eprintln!("Wren showed no main menu: {error}");
        }
    });
}

/// Tells the page to show or hide the sidebar, as the main menu asks.
pub fn send_toggle_sidebar(window: &BrowserWindow) {
    let _ = window.page.web_view.send("sidebar.toggle", &());
}

/// Tells the page of a window laid out as a stack to go to the row above the
/// one that shows (`by` -1) or below it (1), as the main menu asks.
pub fn send_step_row(window: &BrowserWindow, by: isize) {
    let _ = window.page.web_view.send("canvas.stepRow", &by);
}
