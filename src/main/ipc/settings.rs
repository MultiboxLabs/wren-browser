// The user's settings, which every browser window's page reads and the
// Settings window's page changes (settings/ does what follows a change);
// `settings.changed` tells each of them of one. A browser window's page
// opens the Settings window, and the window's page has its own calls: those
// of its window, as any page's, the default browser's, the quit warning,
// updates, shortcuts (shortcuts.rs) and links. src/renderer/ipc/settings.ts is the pages' side.

use std::rc::Rc;

use serde::Serialize;
use wren::{MainThread, WebView};

use super::WindowRef;
use super::default_browser;
use super::window::{PageRef, handle_page_window};
use crate::app::State;
use crate::db::{Settings, SettingsChange};
use crate::platform::PageWindow;
use crate::{settings, updates};

#[derive(Serialize)]
struct Versions {
    app: &'static str,
    runtime: String,
    chromium: String,
}

#[derive(Serialize)]
struct QuitWarning {
    on: bool,
    managed: bool,
}

fn quit_warning(mt: MainThread) -> QuitWarning {
    let warning = mt.quit_warning();
    QuitWarning {
        on: warning.on,
        managed: warning.managed,
    }
}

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
    super::update::handle_settings(web_view, &page);
    super::shortcuts::handle_settings(web_view, &page, mt);

    let _ = web_view.handle("settings.versions", move |()| {
        let info = wren::version_info();
        Ok::<_, String>(Versions {
            app: updates::VERSION,
            runtime: info.wren_version,
            chromium: info.chromium_version,
        })
    });

    // Whether Wren is the default browser, and asking the user to make it
    // so (default_browser.rs).
    default_browser::handle(web_view, mt);

    let _ = web_view.handle("settings.quitWarning", move |()| {
        Ok::<_, String>(quit_warning(mt))
    });
    let _ = web_view.handle("settings.setQuitWarning", move |on: bool| {
        mt.set_quit_warning(on).map_err(super::failed)
    });

    let _ = web_view.handle("settings.openLink", move |link: settings::Link| {
        settings::open_link(&page.app()?, mt, link);
        Ok::<(), String>(())
    });
}

/// The menu, the quit dialog and Chromium's settings can all change this.
pub fn send_quit_warning(state: &State, mt: MainThread) {
    if let Some(page) = settings::window::current(state) {
        let _ = page
            .web_view
            .send("settings.quitWarningChanged", &quit_warning(mt));
    }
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
    broadcast_with_settings_window(state, "settings.changed", settings);
}

/// Sends `name` to every browser window's page and to the Settings window's,
/// for what both show: the settings, and whether Wren is the default browser
/// (default_browser.rs).
pub(super) fn broadcast_with_settings_window(state: &State, name: &str, value: &impl Serialize) {
    for window in state.windows.all() {
        let _ = window.page.web_view.send(name, value);
    }
    if let Some(page) = settings::window::current(state) {
        let _ = page.web_view.send(name, value);
    }
}
