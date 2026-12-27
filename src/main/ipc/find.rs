// The find bar the page draws (components/tab-view/find-bar.tsx), and its
// calls. popovers/find_bar.rs says when it opens and what a find is on.

use serde::Serialize;
use ts_rs::TS;
use wren::{Browser, BrowserTab, Find, WebView};

use super::contract::{contract, on, send};
use super::{WindowRef, with_browser};
use crate::features::popovers::find_bar;
use crate::features::windows::BrowserWindow;

contract! {
    /// The find open in the active tab, or null while none is. Chromium
    /// decides when one opens, and when it ends.
    call GetFind = "find.state" {} -> Option<FindBar>;
    /// The find opened, ended, or changed: its string, or its matches.
    event FindState = "find.state" (Option<FindBar>);
    /// A find opened (⌘F, Find Next), or was asked for again while open.
    /// Heard before `onState` has the bar.
    event ShowFind = "find.show" (FindShown);
    /// As typing in Chrome's bar: its matches are counted and highlighted, and
    /// the first after the current one becomes current. "" clears them.
    call SetFind = "find.set" { text: String } -> ();
    /// To the next match or the previous one, wrapping at the ends.
    call StepFind = "find.step" { backwards: bool } -> ();
    /// Ends the find, the current match left selected, and gives the active
    /// tab's page the keyboard back. `activate` clicks the match, a link, as
    /// Control-Return does.
    call EndFind = "find.end" { activate: bool } -> ();
}

/// The find open in the active tab, as the page's bar shows it.
#[derive(Serialize, TS)]
pub struct FindBar {
    /// The string it looks for.
    query: String,
    /// The matches of it in the page, and the current one, from 1; 0 for
    /// none current. Both -1 before a result for the string.
    count: i32,
    active: i32,
    /// Chromium is still counting: the numbers may change.
    counting: bool,
}

/// A find opening, or asked for again while open.
#[derive(Serialize, TS)]
pub struct FindShown {
    /// The tab it is on: the bar shows with that tab only, not with the
    /// other side of a split when that becomes the active one.
    tab: Option<i32>,
    /// The string the bar has: the page's selection, or the last one found.
    query: String,
    /// The user asked for it, and the field takes the keyboard; not so
    /// when a tab with a find comes back, which opens it unasked.
    focus: bool,
}

pub fn handle(web_view: &WebView, window: &WindowRef) {
    on(web_view, window, |window, _: GetFind| {
        with_browser(window, |_, browser| Ok(bar(browser)))
    });

    on(web_view, window, |window, set: SetFind| {
        with_browser(window, |_, browser| {
            let page = find_bar::page(browser)?;
            browser
                .set_find_string(page, &set.text)
                .map_err(|error| error.to_string())
        })
    });

    on(web_view, window, |window, step: StepFind| {
        with_browser(window, |_, browser| {
            let page = find_bar::page(browser)?;
            let find = if step.backwards {
                Find::Previous
            } else {
                Find::Next
            };
            browser.find(page, find).map_err(|error| error.to_string())
        })
    });

    on(web_view, window, |window, end: EndFind| {
        with_browser(window, |_, browser| {
            find_bar::end(&*window.state()?, browser, end.activate)
        })
    });
}

/// Tells the page the find opened, ended, or changed: its string, or its
/// matches.
pub fn send_find(window: &BrowserWindow, browser: &Browser) {
    send::<FindState>(&window.page.web_view, &bar(browser));
}

/// Tells the page no find is open: its space has no Browser.
pub fn send_no_find(window: &BrowserWindow) {
    send::<FindState>(&window.page.web_view, &None);
}

/// Tells the page a find opened, or was asked for again: its field has the
/// string, and takes the keyboard if `focus`.
pub fn send_show_find(
    window: &BrowserWindow,
    browser: &Browser,
    tab: Option<BrowserTab>,
    focus: bool,
) {
    let shown = FindShown {
        tab: tab.map(BrowserTab::id),
        query: browser
            .find_info()
            .map(|info| info.text)
            .unwrap_or_default(),
        focus,
    };
    send::<ShowFind>(&window.page.web_view, &shown);
    send_find(window, browser);
}

fn bar(browser: &Browser) -> Option<FindBar> {
    find_bar::request(browser)?;
    let info = browser.find_info().ok().filter(|info| info.open)?;
    Some(FindBar {
        query: info.text,
        count: info.match_count,
        active: info.active_match,
        counting: info.counting,
    })
}
