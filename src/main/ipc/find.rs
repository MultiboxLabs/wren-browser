// The find bar the page draws (components/tab-view/find-bar.tsx), and its
// calls. popovers/find_bar.rs says when it opens and what a find is on.
// src/renderer/ipc/find.ts is the page's side.

use serde::{Deserialize, Serialize};
use wren::{Browser, BrowserTab, Find, WebView};

use super::{WindowRef, failed, with_browser};
use crate::popovers::find_bar;
use crate::windows::BrowserWindow;

/// The find open in the active tab, as the page's bar shows it.
#[derive(Serialize)]
struct FindBar {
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
#[derive(Serialize)]
struct Shown {
    /// The tab it is on: the bar shows with that tab only, not with the
    /// other side of a split when that becomes the active one.
    tab: Option<i32>,
    /// The string the bar has: the page's selection, or the last one found.
    query: String,
    /// The user asked for it, and the field takes the keyboard; not so
    /// when a tab with a find comes back, which opens it unasked.
    focus: bool,
}

/// How to step through the matches.
#[derive(Deserialize)]
struct Step {
    backwards: bool,
}

/// How a find ends.
#[derive(Deserialize)]
struct End {
    /// Control-Return: it clicks the current match, a link.
    activate: bool,
}

pub fn handle(web_view: &WebView, window: &WindowRef) {
    // The find open in the active tab, or null; "find.state" says when it
    // changes.
    let weak = window.clone();
    let _ = web_view.handle("find.state", move |()| {
        with_browser(&weak, |_, browser| Ok(bar(browser)))
    });

    // As typing in Chrome's bar: Chromium counts and highlights the
    // string's matches, and goes to the first after the current one.
    let weak = window.clone();
    let _ = web_view.handle("find.set", move |text: String| {
        with_browser(&weak, |_, browser| {
            let page = find_bar::page(browser)?;
            browser.set_find_string(page, &text).map_err(failed)
        })
    });

    // To the next match or the previous one, wrapping at the ends.
    let weak = window.clone();
    let _ = web_view.handle("find.step", move |step: Step| {
        with_browser(&weak, |_, browser| {
            let page = find_bar::page(browser)?;
            let find = if step.backwards {
                Find::Previous
            } else {
                Find::Next
            };
            browser.find(page, find).map_err(failed)
        })
    });

    // Ends the find, the current match left selected, and gives the active
    // tab's page the keyboard back.
    let weak = window.clone();
    let _ = web_view.handle("find.end", move |end: End| {
        with_browser(&weak, |_, browser| {
            find_bar::end(&*weak.state()?, browser, end.activate)
        })
    });
}

/// Tells the page the find opened, ended, or changed: its string, or its
/// matches.
pub fn send_find(window: &BrowserWindow, browser: &Browser) {
    let _ = window.page.web_view.send("find.state", &bar(browser));
}

/// Tells the page no find is open: its space has no Browser.
pub fn send_no_find(window: &BrowserWindow) {
    let _ = window.page.web_view.send("find.state", &None::<FindBar>);
}

/// Tells the page a find opened, or was asked for again: its field has the
/// string, and takes the keyboard if `focus`.
pub fn send_show_find(
    window: &BrowserWindow,
    browser: &Browser,
    tab: Option<BrowserTab>,
    focus: bool,
) {
    let shown = Shown {
        tab: tab.map(BrowserTab::id),
        query: browser
            .find_info()
            .map(|info| info.text)
            .unwrap_or_default(),
        focus,
    };
    let _ = window.page.web_view.send("find.show", &shown);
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
