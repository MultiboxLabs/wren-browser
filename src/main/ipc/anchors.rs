use wren::{Browser, WebView};

use super::contract::{contract, on, send};
use super::{WindowRef, with_browser};
use crate::features::windows::{BrowserWindow, marks};

contract! {
    /// The page's marks (features/address/anchor.tsx) that one of Chromium's
    /// bubbles hangs off now, so their buttons show as pressed while it is
    /// open: "page-info", "extension:<id>".
    call GetShowing = "anchors.showing" {} -> Vec<String>;
    event Showing = "anchors.showing" (Vec<String>);
}

pub fn handle(web_view: &WebView, window: &WindowRef) {
    on(web_view, window, |page, _: GetShowing| {
        with_browser(page, |_, browser| Ok(showing(browser)))
    });
}

/// Tells the page a bubble opened or closed on one of its marks.
pub fn send_anchors(window: &BrowserWindow, browser: &Browser) {
    send::<Showing>(&window.page.web_view, &showing(browser));
}

/// Tells the page no bubble hangs off its marks: its space has no Browser.
pub fn send_no_anchors(window: &BrowserWindow) {
    send::<Showing>(&window.page.web_view, &Vec::new());
}

fn showing(browser: &Browser) -> Vec<String> {
    let mut marks: Vec<String> = marks(browser)
        .into_iter()
        .filter(|(anchor, _)| {
            browser
                .anchor_state(anchor)
                .is_ok_and(|state| state.showing)
        })
        .map(|(_, mark)| mark)
        .collect();
    marks.dedup();
    marks
}
