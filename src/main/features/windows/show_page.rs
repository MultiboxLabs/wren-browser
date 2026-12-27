// The pages Wren shows the user in a tab when asked, such as Import's or
// Chromium's settings: each opens in a new tab of the window the user
// browses in (held_tabs.rs), or brings forward the tab that has one already.

use std::rc::Rc;

use wren::MainThread;

use super::held_tabs;
use crate::app::State;
use crate::features::windows;

/// Shows the page at `url` in the window the user browses in: the tab there
/// on it or on a page under it, if one is, or else a new one.
pub fn show_page(state: &Rc<State>, mt: MainThread, url: &str) {
    let window = windows::browsing_window(state);
    let tab = window
        .as_ref()
        .and_then(|window| window.browser())
        .and_then(|browser| {
            browser.tabs().ok().and_then(|tabs| {
                tabs.tabs
                    .into_iter()
                    .find(|tab| tab.url.starts_with(url))
                    .map(|tab| tab.id)
            })
        });
    match (window, tab) {
        (Some(window), Some(tab)) => {
            if let Err(error) = crate::features::tabs::activate(state, tab) {
                eprintln!("Wren could not show {url}: {error:?}");
            }
            window.page.bring_forward();
        }
        _ => held_tabs::hold(state, mt, [url.to_owned()]),
    }
}
