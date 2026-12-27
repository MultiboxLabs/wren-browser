// The user's settings (db/settings.rs keeps them): what follows a change to
// them, and whether Wren is the default browser, which the Settings window
// shows beside them (window.rs) and the Library's card offers to change. A
// shorter time to archive tabs after archives those it makes due at once,
// the updater follows Automatic Updates and Update Channel, and every profile
// follows the password manager and autofill. Analytics hears of each setting
// the user changes, once it may.

pub mod window;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;
use wren::{DefaultBrowserState, MainThread};

use crate::app::State;
use crate::db::{AddressBar, Settings, SettingsChange};
use crate::features::analytics::{Event, Setting};
use crate::features::profiles::filling::{self, Filler};
use crate::features::tabs::archive;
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

/// Sets what `change` has, does what follows from each setting, tells
/// every window, and gives every setting as it is now. All persisted writes
/// to the settings table go through here so side effects stay in sync.
pub fn update(state: &State, mt: MainThread, change: SettingsChange) -> Result<Settings, String> {
    let joining_beta = change.beta_updates == Some(true) && !state.db.beta_updates()?;
    let settings = state.db.update_settings(change)?;
    if change.automatic_updates.is_some() || change.beta_updates.is_some() {
        state.updates.settings_changed(&settings, joining_beta);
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
        menus::update_front_menu(state, mt);
    }
    state.analytics.set_on(settings.share_usage_data);
    for (setting, value) in changed(&change) {
        state
            .analytics
            .record(Event::SettingChanged { setting, value });
    }
    ipc::broadcast_settings(state, &settings);
    if change.archive_after.is_some() {
        archive::archive_due(state);
    }
    Ok(settings)
}

// The settings the user changes in `change`, with what each is now. Not the
// favourites' tip or the default browser's card, which the user closes, not
// chooses. Note: `onboarding::finish` writes `block_ads_in_new_profiles` and
// `password_manager` through `update`, so gate onboarding if either is ever
// added to `Setting`.
fn changed(change: &SettingsChange) -> Vec<(Setting, Value)> {
    fn value(value: impl Serialize) -> Value {
        serde_json::to_value(value).unwrap_or_default()
    }
    [
        change
            .archive_after
            .map(|after| (Setting::ArchiveAfter, value(after))),
        change
            .auto_picture_in_picture
            .map(|on| (Setting::AutoPictureInPicture, value(on))),
        change
            .automatic_updates
            .map(|on| (Setting::AutomaticUpdates, value(on))),
        change
            .beta_updates
            .map(|on| (Setting::BetaUpdates, value(on))),
        change
            .links_from_apps
            .map(|opens_in| (Setting::LinksFromApps, value(opens_in))),
        change
            .share_usage_data
            .map(|on| (Setting::ShareUsageData, value(on))),
    ]
    .into_iter()
    .flatten()
    .collect()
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

/// Asks macOS whether Wren is the default browser, at startup and as it
/// changes. Update Set as Default Browser, every window's Library and the
/// Settings window.
pub fn check_default_browser(state: &Rc<State>, mt: MainThread) {
    let state = Rc::downgrade(state);
    mt.default_browser_state(move |result| {
        let (Some(state), Ok(default)) = (state.upgrade(), result) else {
            return;
        };
        state.settings.default_browser.set(Some(default));
        menus::set_default_browser_item(mt, Some(default));
        ipc::broadcast_default_browser(&state, default);
    });
}
