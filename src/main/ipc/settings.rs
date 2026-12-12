// The user's settings, which every browser window's page reads and the
// Settings window's page changes (settings/ does what follows a change);
// `settings.changed` tells each of them of one. A browser window's page
// opens the Settings window, and the window's page has its own calls: those
// of its window, as any page's, the default browser's, and showing
// Chromium's settings. src/renderer/ipc/settings.ts is the pages' side.

use std::rc::Rc;

use wren::{MainThread, WebView};

use super::WindowRef;
use super::default_browser;
use super::window::{PageRef, handle_page_window};
use crate::app::State;
use crate::db::{Settings, SettingsChange};
use crate::platform::PageWindow;
use crate::settings;

/// A browser window's page: it reads the settings, and opens the Settings
/// window.
pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    handle_values(web_view, window);

    // The Library's Settings button.
    let weak = window.clone();
    let _ = web_view.handle("settings.showWindow", move |()| {
        settings::window::show(&weak.app()?, mt);
        Ok::<(), String>(())
    });
}

/// The Settings window's page.
pub fn handle_settings_window(window: &Rc<PageWindow>, state: &Rc<State>, mt: MainThread) {
    let page = handle_page_window(window, state, mt);
    let web_view = &window.web_view;
    handle_values(web_view, &page);

    // Whether Wren is the default browser, and asking the user to make it
    // so (default_browser.rs).
    default_browser::handle(web_view, mt);

    // More Settings…: Chromium's own, in a tab of the window the user
    // browses in.
    let _ = web_view.handle("settings.showChromium", move |()| {
        settings::show_chromium_settings(&page.app()?, mt);
        Ok::<(), String>(())
    });
}

// The settings as they are, and changing them, which both pages call.
fn handle_values(web_view: &WebView, page: &impl PageRef) {
    let weak = page.clone();
    let _ = web_view.handle("settings.get", move |()| weak.app()?.db.settings());

    // Sets what it is given, and answers with every setting as it is now.
    let weak = page.clone();
    let _ = web_view.handle("settings.update", move |change: SettingsChange| {
        let state = weak.app()?;
        settings::update(&state, change)
    });
}

/// Tells every window the settings as they are now, the Settings window too.
pub fn broadcast_settings(state: &State, settings: &Settings) {
    for window in state.windows.all() {
        let _ = window.page.web_view.send("settings.changed", settings);
    }
    if let Some(page) = settings::window::current(state) {
        let _ = page.web_view.send("settings.changed", settings);
    }
}
