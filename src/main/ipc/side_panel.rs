use serde::Serialize;
use ts_rs::TS;
use wren::{Browser, WebView};

use super::contract::{contract, on, send};
use super::{WindowRef, with_browser};
use crate::app::State;
use crate::features::windows::{self, BrowserWindow};

contract! {
    /// The side panel now; `onState` says when it changes, Chromium's own
    /// opening of one included.
    call GetState = "sidePanel.state" {} -> SidePanel;
    event StateChanged = "sidePanel.state" (SidePanel);
    /// Opens a panel by Chromium's name for it.
    call Show = "sidePanel.show" { id: String } -> ();
    call Close = "sidePanel.close" {} -> ();
    /// The width the user drags the panel to, as they drag, which Chromium
    /// keeps for the kind of panel.
    call SetWidth = "sidePanel.setWidth" { width: f64 } -> ();
}

/// The Browser's side panel: which is open, if one is, and how wide.
#[derive(Serialize, TS)]
#[ts(rename = "SidePanelState")]
pub struct SidePanel {
    open: bool,
    /// Chromium's name for it ("ReadingList", "Bookmarks", ...).
    id: String,
    /// In Chromium's language.
    title: String,
    /// An extension's panel: its action's icon, as an icon ID
    /// (`iconUrl`).
    icon: Option<String>,
    width: f64,
}

pub fn handle(web_view: &WebView, window: &WindowRef) {
    on(web_view, window, |page, _: GetState| {
        with_browser(page, |_, browser| Ok(side_panel(&*page.state()?, browser)))
    });

    on(web_view, window, |page, show: Show| {
        with_browser(page, |_, browser| {
            windows::show_side_panel(&*page.state()?, browser, &show.id)
        })
    });

    on(web_view, window, |page, _: Close| {
        with_browser(page, |_, browser| {
            browser
                .close_side_panel()
                .map_err(|error| error.to_string())
        })
    });

    on(web_view, window, |page, set: SetWidth| {
        with_browser(page, |_, browser| {
            browser
                .set_side_panel_width(set.width)
                .map_err(|error| error.to_string())
        })
    });
}

/// Tells the page the side panel opened, closed, or changed width.
pub fn send_side_panel(state: &State, window: &BrowserWindow, browser: &Browser) {
    send::<StateChanged>(&window.page.web_view, &side_panel(state, browser));
}

/// Tells the page no side panel is open: its space has no Browser.
pub fn send_no_side_panel(window: &BrowserWindow) {
    let none = SidePanel {
        open: false,
        icon: None,
        id: String::new(),
        title: String::new(),
        width: 0.0,
    };
    send::<StateChanged>(&window.page.web_view, &none);
}

fn side_panel(app: &State, browser: &Browser) -> SidePanel {
    let (open, id, title, width) = match browser.side_panel() {
        Ok(panel) => (panel.open, panel.id, panel.title, panel.width),
        Err(_) => (false, String::new(), String::new(), 0.0),
    };
    SidePanel {
        open,
        icon: id
            .strip_prefix("Extension")
            .and_then(|extension| browser.extension_action_icon_png(extension, 16, 2.0, false))
            .map(|png| app.pages.icons.id(png)),
        id,
        title,
        width,
    }
}
