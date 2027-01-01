// The user's settings (db/settings.rs keeps them): what follows a change to
// them, and whether Wren is the default browser, which the Settings window
// shows beside them (window.rs) and the Library's card offers to change. A
// shorter time to archive or unload tabs after does so at once to those due,
// the updater follows Automatic Updates and Update Channel, and every profile
// follows the password manager and autofill. Analytics hears of each setting
// the user changes, once it may.

pub mod window;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;
use wren::{DefaultBrowser, DefaultBrowserState, MainThread};

use crate::app::State;
use crate::db::{AddressBar, Settings, SettingsChange};
use crate::features::analytics::{self, Event, Setting};
use crate::features::commands;
use crate::features::profiles::filling::{self, Filler};
use crate::features::tabs::{archive, unload};
use crate::features::updates;
use crate::features::windows;
use crate::ipc;
use crate::menus;
use crate::platform::PageWindow;

pub(crate) struct SettingsWindow {
    pub(crate) page: Rc<PageWindow>,
    pub(crate) closing: Rc<Cell<bool>>,
}

/// What `settings/` keeps between calls: the singleton Settings window (plus
/// whether its close is already in flight) and the last default-browser state
/// reported by the OS.
#[derive(Default)]
pub struct SettingsState {
    pub(crate) window: RefCell<Option<SettingsWindow>>,
    pub(crate) default_browser: Cell<Option<DefaultBrowserState>>,
}

/// The last default-browser state reported by the OS, if known.
pub fn default_browser(state: &State) -> Option<DefaultBrowserState> {
    state.settings.default_browser.get()
}

/// Whether the user can make Wren the default browser: not once it is, nor
/// where policy keeps them from it. Before the system says, they may try.
pub fn can_set_default_browser(default: Option<DefaultBrowserState>) -> bool {
    default.is_none_or(|default| default.state != DefaultBrowser::Yes && default.can_set)
}

/// Sets what `change` has, does what follows from each setting, tells
/// every window, and gives every setting as it is now. All persisted writes
/// to the settings table go through here so side effects stay in sync.
pub fn update(state: &State, mt: MainThread, change: SettingsChange) -> Result<Settings, String> {
    apply_update(state, mt, change, true)
}

/// Same as `update`, for choices saved when onboarding finishes: applies all
/// side effects without recording `Event::SettingChanged` analytics.
pub fn update_from_onboarding(
    state: &State,
    mt: MainThread,
    change: SettingsChange,
) -> Result<Settings, String> {
    apply_update(state, mt, change, false)
}

fn apply_update(
    state: &State,
    mt: MainThread,
    change: SettingsChange,
    record_analytics: bool,
) -> Result<Settings, String> {
    let before = state.db.settings()?;
    let joining_beta = change.beta_updates == Some(true) && !before.beta_updates;
    let settings = state.db.update_settings(change)?;
    if change.automatic_updates.is_some() || change.beta_updates.is_some() {
        updates::settings_changed(state, &settings, joining_beta);
    }
    for (filler, on) in [
        (Filler::PasswordManager, change.password_manager),
        (Filler::Autofill, change.autofill),
    ] {
        if let Some(on) = on {
            filling::set(state, mt, filler, on);
        }
    }
    if change.layout_mode.is_some() {
        commands::update_front_menu(state, mt);
    }
    analytics::set_on(state, settings.share_usage_data);
    if record_analytics {
        for (setting, value) in changed(&before, &settings) {
            analytics::record(state, Event::SettingChanged { setting, value });
        }
    }
    ipc::broadcast_settings(state, &settings);
    if change.archive_after.is_some() {
        archive::archive_due(state);
    }
    if change.unload_after.is_some() {
        unload::unload_due(state);
    }
    Ok(settings)
}

// The settings that actually changed between `before` and `after`, with what
// each is now. Not the favourites' tip or the default browser's card, which
// the user closes, not chooses.
fn changed(before: &Settings, after: &Settings) -> Vec<(Setting, Value)> {
    fn value(value: impl Serialize) -> Value {
        serde_json::to_value(value).unwrap_or_default()
    }
    let mut out = Vec::new();
    if before.archive_after != after.archive_after {
        out.push((Setting::ArchiveAfter, value(after.archive_after)));
    }
    if before.unload_after != after.unload_after {
        out.push((Setting::UnloadAfter, value(after.unload_after)));
    }
    if before.auto_picture_in_picture != after.auto_picture_in_picture {
        out.push((
            Setting::AutoPictureInPicture,
            value(after.auto_picture_in_picture),
        ));
    }
    if before.automatic_updates != after.automatic_updates {
        out.push((Setting::AutomaticUpdates, value(after.automatic_updates)));
    }
    if before.beta_updates != after.beta_updates {
        out.push((Setting::BetaUpdates, value(after.beta_updates)));
    }
    if before.links_from_apps != after.links_from_apps {
        out.push((Setting::LinksFromApps, value(after.links_from_apps)));
    }
    if before.share_usage_data != after.share_usage_data {
        out.push((Setting::ShareUsageData, value(after.share_usage_data)));
    }
    out
}

/// Pages the Settings window can open in a browser tab.
#[derive(Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "SettingsLink")]
pub enum Link {
    Chromium,
    Extensions,
    ChromeWebStore,
    ReleaseNotes,
    ReportProblem,
    Repository,
    UBlockOrigin,
    KagiBangs,
    Sparkle,
    Velopack,
    HenrikRuscon,
    RadianBrowser,
}

pub fn open_link(state: &Rc<State>, mt: MainThread, link: Link) {
    // More Settings and Manage Extensions can reuse a tab open on their page.
    // The rest always open a new tab, so none takes someone back to an issue
    // they were writing.
    let url = match link {
        Link::Chromium => return windows::show_page(state, mt, "chrome://settings/"),
        Link::Extensions => return windows::show_page(state, mt, "chrome://extensions/"),
        Link::ChromeWebStore => "https://chromewebstore.google.com",
        Link::ReleaseNotes => "https://wrenbrowser.com/releases",
        Link::ReportProblem => {
            "https://github.com/MultiboxLabs/wren-browser/issues/new?template=bug_report.yml"
        }
        Link::Repository => "https://github.com/MultiboxLabs/wren-browser",
        Link::UBlockOrigin => "https://github.com/gorhill/uBlock",
        Link::KagiBangs => "https://github.com/kagisearch/bangs",
        Link::Sparkle => "https://github.com/sparkle-project/Sparkle",
        Link::Velopack => "https://github.com/velopack/velopack",
        Link::HenrikRuscon => "https://x.com/henrikruscon",
        Link::RadianBrowser => "https://x.com/oleksiibe",
    };
    windows::open_in_tabs(state, mt, [url.to_owned()]);
}

/// Moves the address to the other place, atop the sidebar or atop the page
/// (the main menu's Toggle Address Bar), and tells every window. With no
/// sidebar it is always atop the page, and the choice is left as it is.
pub fn toggle_address_bar(state: &State, mt: MainThread) -> Result<(), String> {
    if !windows::layout(state).sidebar {
        return Ok(());
    }
    let address_bar = match state.db.settings()?.address_bar {
        AddressBar::Sidebar => AddressBar::Top,
        AddressBar::Top => AddressBar::Sidebar,
    };
    let change = SettingsChange {
        address_bar: Some(address_bar),
        ..SettingsChange::default()
    };
    update(state, mt, change).map(drop)
}

fn record_default_browser(state: &State, mt: MainThread, default: DefaultBrowserState) {
    state.settings.default_browser.set(Some(default));
    menus::set_default_browser_item(mt, Some(default));
    ipc::broadcast_default_browser(state, default);
}

/// Asks the OS whether Wren is the default browser, updates cached state,
/// menus and pages on success, and passes the result to `done`.
pub fn default_browser_state(
    state: &Rc<State>,
    mt: MainThread,
    done: impl FnOnce(Result<DefaultBrowserState, String>) + 'static,
) {
    let weak = Rc::downgrade(state);
    mt.default_browser_state(move |result| {
        let result = result.map_err(|error| error.to_string());
        if let (Some(state), Ok(default)) = (weak.upgrade(), result.as_ref().copied()) {
            record_default_browser(&state, mt, default);
        }
        done(result);
    });
}

/// Asks the OS to make Wren the default browser, updates cached state, menus
/// and pages on success, and passes the result to `done`.
pub fn set_default_browser(
    state: &Rc<State>,
    mt: MainThread,
    done: impl FnOnce(Result<DefaultBrowserState, String>) + 'static,
) {
    let weak = Rc::downgrade(state);
    mt.set_default_browser(move |result| {
        let result = result.map_err(|error| error.to_string());
        if let (Some(state), Ok(default)) = (weak.upgrade(), result.as_ref().copied()) {
            record_default_browser(&state, mt, default);
        }
        done(result);
    });
}

/// Asks the OS whether Wren is the default browser, at startup and as it
/// changes. Updates Set as Default Browser, every window's Library and the
/// Settings window.
pub fn check_default_browser(state: &Rc<State>, mt: MainThread) {
    default_browser_state(state, mt, |_| {});
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::db::LinksFromApps;

    #[test]
    fn changed_reports_only_settings_whose_value_actually_changed() {
        let before = Settings::default();
        assert!(changed(&before, &before).is_empty());

        let after = Settings {
            automatic_updates: !before.automatic_updates,
            links_from_apps: LinksFromApps::Tab,
            share_usage_data: !before.share_usage_data,
            ..before
        };
        let events = changed(&before, &after);
        assert_eq!(events.len(), 3);
        assert!(matches!(events[0].0, Setting::AutomaticUpdates));
        assert_eq!(events[0].1, json!(!before.automatic_updates));
        assert!(matches!(events[1].0, Setting::LinksFromApps));
        assert_eq!(events[1].1, json!("tab"));
        assert!(matches!(events[2].0, Setting::ShareUsageData));
        assert_eq!(events[2].1, json!(!before.share_usage_data));
    }
}
