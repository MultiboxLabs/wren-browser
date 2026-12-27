// The tab switcher's call and messages: tab_switcher.rs hears its keys, and
// the page draws it (components/tab-switcher/). src/renderer/ipc/tab-switcher.ts
// is the page's side.

use wren::WebView;

use super::WindowRef;
use crate::tab_switcher;
use crate::windows::BrowserWindow;

pub fn handle(web_view: &WebView, window: &WindowRef) {
    let weak = window.clone();
    let _ = web_view.handle("tabSwitcher.closed", move |()| {
        tab_switcher::closed(&*weak.state()?, weak.id);
        Ok::<_, String>(())
    });
}

/// Tells the page to select the tab `by` places on, opening the switcher if it
/// is closed.
pub fn send_tab_switcher_step(window: &BrowserWindow, by: i32) {
    let _ = window.page.web_view.send("tabSwitcher.step", &by);
}

/// Tells the page to go to the tab selected.
pub fn send_tab_switcher_release(window: &BrowserWindow) {
    let _ = window.page.web_view.send("tabSwitcher.release", &());
}

/// Tells the page to close the switcher and stay on its tab.
pub fn send_tab_switcher_cancel(window: &BrowserWindow) {
    let _ = window.page.web_view.send("tabSwitcher.cancel", &());
}
