// The tab switcher's call and messages: tab_switcher.rs hears its keys, and
// the page draws it (components/tab-switcher/).

use wren::WebView;

use super::WindowRef;
use super::contract::{contract, on, send};
use crate::features::tab_switcher;
use crate::features::windows::BrowserWindow;

contract! {
    /// Tab Switcher (Forward)'s key (1) or (Back)'s (-1), held or repeating:
    /// opens the switcher, or moves its selection. The app hears it wherever
    /// the keyboard is, in a tab's page too.
    event Step = "tabSwitcher.step" (i32);
    /// The key's modifier was let go: the tab selected is shown.
    event Release = "tabSwitcher.release" (());
    /// Escape: it closes, and the active tab stays.
    event Cancel = "tabSwitcher.cancel" (());
    /// The page closed it itself, before the modifier was let go: Escape is
    /// the page's again.
    call Closed = "tabSwitcher.closed" {} -> ();
}

pub fn handle(web_view: &WebView, window: &WindowRef) {
    on(web_view, window, |page, _: Closed| {
        tab_switcher::closed(&*page.state()?, page.id);
        Ok(())
    });
}

/// Tells the page to select the tab `by` places on, opening the switcher if it
/// is closed.
pub fn send_tab_switcher_step(window: &BrowserWindow, by: i32) {
    send::<Step>(&window.page.web_view, &by);
}

/// Tells the page to go to the tab selected.
pub fn send_tab_switcher_release(window: &BrowserWindow) {
    send::<Release>(&window.page.web_view, &());
}

/// Tells the page to close the switcher and stay on its tab.
pub fn send_tab_switcher_cancel(window: &BrowserWindow) {
    send::<Cancel>(&window.page.web_view, &());
}
