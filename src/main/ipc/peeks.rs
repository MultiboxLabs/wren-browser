// What the page asks of a peek in front of another tab (peeks/): its three
// buttons, a click on the tab behind it, which closes it as Close does, and the
// place of the tab behind, once a peek that has returned fills the tab.
// The app tells the page when the main menu's Open as Tab asks the peek to
// expand, which it grows to fill the box as its own button does. However a
// peek closes, the page hears it from the peek's <wren-view>.
// What the page is told of the peeks comes with its tabs (tabs.rs).

use wren::{BrowserTab, MainThread, WebView};

use super::browser::tab;
use super::contract::{contract, on, send};
use super::{WindowRef, with_browser};
use crate::features::peeks;
use crate::features::windows::BrowserWindow;

contract! {
    /// Closes the peek, and shows the tab behind it again.
    call Close = "peeks.close" { tab: i32 } -> ();
    /// Makes the peek a tab of the list, at its top.
    call Expand = "peeks.expand" { tab: i32 } -> ();
    /// Makes the peek and the tab behind it a split in the list, the peek on
    /// the right.
    call Split = "peeks.split" { tab: i32 } -> ();
    /// Gives the peek, which has returned to where it left from and now fills
    /// the tab, the place of the pin's tab behind it.
    call TakePlace = "peeks.takePlace" { tab: i32 } -> ();
    /// The main menu's Open as Tab asks this peek to expand.
    event ExpandAsked = "peeks.expandAsked" (i32);
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    on(web_view, window, move |page, of: Close| {
        with_browser(page, |_, browser| {
            peeks::close(&*page.state()?, tab(mt, browser, of.tab)?)
        })
    });

    on(web_view, window, move |page, of: Expand| {
        with_browser(page, |_, browser| {
            peeks::expand(&*page.state()?, mt, browser, tab(mt, browser, of.tab)?)
        })
    });

    on(web_view, window, move |page, of: TakePlace| {
        with_browser(page, |_, browser| {
            peeks::take_place(&*page.state()?, tab(mt, browser, of.tab)?)
        })
    });

    on(web_view, window, move |page, of: Split| {
        with_browser(page, |_, browser| {
            peeks::split(&*page.state()?, mt, browser, tab(mt, browser, of.tab)?)
        })
    });
}

/// Tells the page that the main menu's Open as Tab asks peek `tab` to
/// expand, which it grows to fill the box as the peek's own button does.
pub fn send_expand_peek(window: &BrowserWindow, tab: BrowserTab) {
    send::<ExpandAsked>(&window.page.web_view, &tab.id());
}
