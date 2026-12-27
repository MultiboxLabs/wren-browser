// The user's settings, which every browser window's page reads and the
// Settings window's page changes (settings/ does what follows a change);
// `settings.onChanged` tells each of them of one. A browser window's page
// opens the Settings window, and the window's page has its own calls: those
// of its window, as any page's, the default browser's, the quit warning,
// updates, shortcuts (shortcuts.rs) and links.

use std::rc::Rc;

use serde::Serialize;
use ts_rs::TS;
use wren::{MainThread, WebView};

use super::contract::{contract, on, send};
use super::page::PageRef;
use super::window::handle_page_window;
use super::{WindowRef, broadcast_with_settings_window, default_browser, failed};
use crate::app::State;
use crate::db::{Settings, SettingsChange};
use crate::platform::{self, PageWindow};
use crate::{settings, updates};

contract! {
    call GetVersions = "settings.versions" {} -> Versions;
    call GetQuitWarning = "settings.quitWarning" {} -> QuitWarning;
    call SetQuitWarning = "settings.setQuitWarning" { on: bool } -> ();
    event QuitWarningChanged = "settings.quitWarningChanged" (QuitWarning);
    call Get = "settings.get" {} -> Settings;
    /// Sets what is given, and answers with every setting as it is now.
    call Update = "settings.update" { change: SettingsChange } -> Settings;
    /// A setting changed, in this window or another.
    event Changed = "settings.changed" (Settings);
    /// Opens the Settings window, or brings it forward (a browser window's
    /// page).
    call ShowWindow = "settings.showWindow" {} -> ();
    /// Opens a destination from the Settings window in a browser tab.
    call OpenLink = "settings.openLink" { link: settings::Link } -> ();
}

/// The running app and the framework it loaded, for About.
#[derive(Serialize, TS)]
pub struct Versions {
    app: &'static str,
    runtime: String,
    chromium: String,
}

/// The warning before Wren quits: whether this platform has one, whether it is
/// on, and whether policy sets it.
#[derive(Debug, PartialEq, Eq, Serialize, TS)]
pub struct QuitWarning {
    supported: bool,
    on: bool,
    managed: bool,
}

fn quit_warning_for(supported: bool, on: bool, managed: bool) -> QuitWarning {
    if !supported {
        return QuitWarning {
            supported: false,
            on: false,
            managed: false,
        };
    }
    QuitWarning {
        supported: true,
        on,
        managed,
    }
}

fn quit_warning(mt: MainThread) -> QuitWarning {
    if !platform::HAS_QUIT_WARNING {
        return quit_warning_for(false, false, false);
    }
    let warning = mt.quit_warning();
    quit_warning_for(true, warning.on, warning.managed)
}

/// A browser window's page: it reads the settings, and opens the Settings
/// window.
pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    handle_values(web_view, window);

    on(web_view, window, move |page, _: ShowWindow| {
        settings::window::show(&page.app()?, mt);
        Ok(())
    });
}

/// The Settings window's page.
pub fn handle_settings_window(window: &Rc<PageWindow>, state: &Rc<State>, mt: MainThread) {
    let page = handle_page_window(window, state, mt);
    let web_view = &window.web_view;
    handle_values(web_view, &page);
    super::update::handle_settings(web_view, &page);
    super::shortcuts::handle_settings(web_view, &page, mt);
    super::perf::handle_page(web_view, &page);

    default_browser::handle(web_view, mt);

    on(web_view, &page, |_, _: GetVersions| {
        let info = wren::version_info();
        Ok(Versions {
            app: updates::VERSION,
            runtime: info.wren_version,
            chromium: info.chromium_version,
        })
    });

    on(web_view, &page, move |_, _: GetQuitWarning| {
        Ok(quit_warning(mt))
    });

    on(web_view, &page, move |_, set: SetQuitWarning| {
        if !platform::HAS_QUIT_WARNING {
            return Ok(());
        }
        mt.set_quit_warning(set.on).map_err(failed)
    });

    on(web_view, &page, move |page, open: OpenLink| {
        settings::open_link(&page.app()?, mt, open.link);
        Ok(())
    });
}

/// The menu, the quit dialog and Chromium's settings can all change this.
pub fn send_quit_warning(state: &State, mt: MainThread) {
    if let Some(page) = settings::window::current(state) {
        send::<QuitWarningChanged>(&page.web_view, &quit_warning(mt));
    }
}

// The settings as they are, and changing them, which both pages call.
fn handle_values(web_view: &WebView, page: &impl PageRef) {
    on(web_view, page, |page, _: Get| page.app()?.db.settings());

    on(web_view, page, |page, update: Update| {
        settings::update(&*page.app()?, update.change)
    });
}

/// Tells every window the settings as they are now, the Settings window too.
pub fn broadcast_settings(state: &State, settings: &Settings) {
    broadcast_with_settings_window::<Changed>(state, settings);
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn quit_warning_for_supported_preserves_state() {
        let on = quit_warning_for(true, true, false);
        assert_eq!(
            on,
            QuitWarning {
                supported: true,
                on: true,
                managed: false,
            }
        );
        assert_eq!(
            serde_json::to_value(&on).unwrap(),
            json!({ "supported": true, "on": true, "managed": false })
        );

        let managed = quit_warning_for(true, false, true);
        assert_eq!(
            managed,
            QuitWarning {
                supported: true,
                on: false,
                managed: true,
            }
        );
    }

    #[test]
    fn quit_warning_for_unsupported_clears_state() {
        let unsupported = quit_warning_for(false, true, true);
        assert_eq!(
            unsupported,
            QuitWarning {
                supported: false,
                on: false,
                managed: false,
            }
        );
        assert_eq!(
            serde_json::to_value(&unsupported).unwrap(),
            json!({ "supported": false, "on": false, "managed": false })
        );
    }
}
