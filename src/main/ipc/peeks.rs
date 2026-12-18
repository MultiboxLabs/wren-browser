// What the page asks of a peek in front of another tab (peeks/): its three
// buttons, and a click on the tab behind it, which closes it as Close does.
// The app tells the page when the main menu's Open as Tab asks the peek to
// expand, which it grows to fill the box as its own button does. However a
// peek closes, the page hears it from the peek's <wren-view>.
// src/renderer/ipc/peeks.ts is the page's side. What the page is told of the
// peeks comes with its tabs (tabs.rs).

use wren::{BrowserTab, MainThread, WebView};

use super::browser::tab;
use super::{WindowRef, with_browser};
use crate::peeks;
use crate::windows::BrowserWindow;

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    // The peek closes, and the tab behind it is shown again.
    let weak = window.clone();
    let _ = web_view.handle("peeks.close", move |id: i32| {
        with_browser(&weak, |_, browser| {
            let state = weak.state()?;
            peeks::close(&state, tab(mt, browser, id)?)
        })
    });

    // The peek becomes a tab of the list.
    let weak = window.clone();
    let _ = web_view.handle("peeks.expand", move |id: i32| {
        with_browser(&weak, |_, browser| {
            let state = weak.state()?;
            peeks::expand(&state, mt, browser, tab(mt, browser, id)?)
        })
    });

    // The peek and the tab behind it become a split of the list.
    let weak = window.clone();
    let _ = web_view.handle("peeks.split", move |id: i32| {
        with_browser(&weak, |_, browser| {
            let state = weak.state()?;
            peeks::split(&state, mt, browser, tab(mt, browser, id)?)
        })
    });
}

/// Tells the page that the main menu's Open as Tab asks peek `tab` to
/// expand, which it grows to fill the box as the peek's own button does.
pub fn send_expand_peek(window: &BrowserWindow, tab: BrowserTab) {
    let _ = window.page.web_view.send("peeks.expandAsked", &tab.id());
}
