use wren::WebView;

use super::contract::{contract, on, send};
use super::{WindowRef, with_window};
use crate::db::SidebarState;
use crate::features::sidebar;
use crate::features::windows::{BrowserWindow, HoverRegions};

contract! {
    /// What was saved, or null for nothing yet.
    call GetState = "sidebar.state" {} -> Option<SidebarState>;
    /// Keeps the sidebar as the user left it.
    call Save = "sidebar.save" { state: SidebarState } -> ();
    /// Where the pointer brings the sidebar out and keeps it out, as the
    /// window's size or the sidebar changes: the app watches every move,
    /// beyond the window too. Answers whether it is over now; `onHovered`
    /// says when that changes.
    call SetHoverRegions = "sidebar.setHoverRegions" { regions: HoverRegions } -> bool;
    event Hovered = "sidebar.hovered" (bool);
}

pub fn handle(web_view: &WebView, window: &WindowRef) {
    on(web_view, window, |page, _: GetState| {
        Ok(page.state()?.sidebar.store.load())
    });

    on(web_view, window, |page, save: Save| {
        sidebar::save_state(&*page.state()?, &save.state)
    });

    // windows/window/hover.rs follows the pointer.
    on(web_view, window, |page, set: SetHoverRegions| {
        with_window(page, |window| {
            Ok(window.sidebar_hover.follow(&window.page, set.regions))
        })
    });
}

/// Checks whether the pointer is over the window's sidebar, as it moves or
/// the window comes into use or goes out of it, and tells the page if that
/// changed.
pub fn check_sidebar_hover(window: &BrowserWindow) {
    if let Some(over) = window.sidebar_hover.check(&window.page) {
        send::<Hovered>(&window.page.web_view, &over);
    }
}
