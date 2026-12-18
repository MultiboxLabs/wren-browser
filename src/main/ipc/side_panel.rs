use serde::Serialize;
use wren::{Browser, WebView};

use super::{WindowRef, failed, with_browser};
use crate::analytics::Event;
use crate::app::State;
use crate::windows::BrowserWindow;

/// The Browser's side panel: which is open, if one is, and how wide.
#[derive(Serialize)]
pub struct SidePanel {
    open: bool,
    /// Chromium's name for it ("ReadingList", "Bookmarks", ...).
    id: String,
    /// In Chromium's language.
    title: String,
    /// An extension's panel: its action's icon, as an icon ID.
    icon: Option<String>,
    width: f64,
}

pub fn handle(web_view: &WebView, window: &WindowRef) {
    // The side panel; "sidePanel.state" says when it changes, Chromium's
    // own opening of one included.
    let weak = window.clone();
    let _ = web_view.handle("sidePanel.state", move |()| {
        with_browser(&weak, |_, browser| {
            let state = weak.state()?;
            Ok(side_panel(&state, browser))
        })
    });

    // Opens a panel by Chromium's name for it.
    let weak = window.clone();
    let _ = web_view.handle("sidePanel.show", move |id: String| {
        with_browser(&weak, |_, browser| {
            browser.show_side_panel(&id).map_err(failed)?;
            weak.state()?.analytics.record(Event::SidePanelOpened);
            Ok(())
        })
    });

    let weak = window.clone();
    let _ = web_view.handle("sidePanel.close", move |()| {
        with_browser(&weak, |_, browser| {
            browser.close_side_panel().map_err(failed)
        })
    });

    // The width the user drags the panel to, which Chromium keeps for the
    // kind of panel.
    let weak = window.clone();
    let _ = web_view.handle("sidePanel.setWidth", move |width: f64| {
        with_browser(&weak, |_, browser| {
            browser.set_side_panel_width(width).map_err(failed)
        })
    });
}

/// Tells the page the side panel opened, closed, or changed width.
pub fn send_side_panel(state: &State, window: &BrowserWindow, browser: &Browser) {
    let _ = window
        .page
        .web_view
        .send("sidePanel.state", &side_panel(state, browser));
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
    let _ = window.page.web_view.send("sidePanel.state", &none);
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
