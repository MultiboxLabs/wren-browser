// The core: the app's state (`State`) and startup, here; Wren Runtime's
// callbacks (callbacks.rs); which release channel this build is (channel.rs);
// carrying main-thread values across worker threads (main_thread.rs); and the
// UI's text (strings.rs, generated from src/strings/ by
// scripts/generate/strings.ts). A callback finds the part an event is for and
// calls it. What happens then is the part's to decide.

mod callbacks;
pub mod channel;
pub mod main_thread;
#[rustfmt::skip]
pub mod strings;

pub use callbacks::Wren;

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use wren::{MainThread, Profile};

use channel::Channel;

use crate::db::{Db, Settings};
use crate::features::analytics::{self, Analytics};
use crate::features::commands::{self, Commands};
use crate::features::downloads::Downloads;
use crate::features::extensions::Extensions;
use crate::features::import::Import;
use crate::features::omnibox;
use crate::features::onboarding::{self, Onboarding};
use crate::features::peeks::Peeks;
use crate::features::pins::Pins;
use crate::features::profiles::{self, Profiles};
use crate::features::quit_warning::QuitWarning;
use crate::features::recovery::{self, Recovery};
use crate::features::settings::{self, SettingsState};
use crate::features::shortcuts::Shortcuts;
use crate::features::sidebar::Sidebar;
use crate::features::spaces;
use crate::features::tab_switcher::TabSwitcher;
use crate::features::tabs::{self, Tabs};
use crate::features::updates::{self, Updates};
use crate::features::visualiser::{self, Visualiser};
use crate::features::windows::{self, Windows};
use crate::pages::{Pages, Source};
use crate::platform::PageWindow;
use crate::testing::Perf;

// What the app holds, shared with the closures it hands Wren.
pub struct State {
    // The pages', not the user's.
    pub(crate) ui_profile: RefCell<Option<Profile>>,
    /// What the pages serve (`pages/`): files, icons and tab previews.
    pub pages: Pages,
    /// Open browser windows, undocked DevTools, Mini Wrens, session restore
    /// count and held tabs (windows/).
    pub windows: Windows,
    // What the sidebar keeps: saved state in `data` and cross-window drag
    // tokens (sidebar/).
    pub sidebar: Sidebar,
    /// What the app keeps of its own, spaces for now.
    pub db: Db,
    pub analytics: Analytics,
    /// What `tabs/` keeps: roles, previews, divider drag, input
    /// locks and pending close counts (tabs/).
    pub tabs: Tabs,
    /// What `pins/` keeps: cached rows of open pins (pins/).
    pub pins: Pins,
    /// The peeks in front of pins' tabs (peeks/).
    pub peeks: Peeks,
    /// What `profiles/` keeps: filling settings, loaded profiles and synced
    /// profile IDs (profiles/).
    pub profiles: Profiles,
    /// What `downloads/` keeps: cached file kinds and thumbnails (downloads/).
    pub downloads: Downloads,
    /// What `extensions/` keeps: shipped ad blocker index and Wren Components
    /// bridge (extensions/).
    pub extensions: Extensions,
    /// What `import/` keeps: the migration run and pending extension pins
    /// (import/).
    pub import: Import,
    /// The sidebar's performance run, if this is one.
    pub perf: Option<Perf>,
    /// The warning before quitting a window's page shows (quit_warning.rs).
    pub quit_warning: QuitWarning,
    /// What the user was asked and told as the database did not open as they
    /// left it (recovery.rs).
    pub recovery: Recovery,
    /// The tab switcher, while it is open, and what hears the keys that end it
    /// (tab_switcher.rs).
    pub tab_switcher: TabSwitcher,
    /// Main-menu and shortcut command state: front-window enablement and
    /// cold-launch buffered commands (commands/).
    pub commands: Commands,
    /// The onboarding window, while the user goes through it (onboarding.rs).
    pub onboarding: Onboarding,
    /// What `settings/` keeps: the Settings window and last known default
    /// browser state (settings/).
    pub settings: SettingsState,
    /// The keys Wren runs, as the main menu set them last (shortcuts/).
    pub(crate) shortcuts: Shortcuts,
    /// The app's own updates (updates.rs).
    pub updates: Updates,
    /// The Browser Visualiser's window, while it is open (visualiser.rs).
    pub visualiser: Visualiser,
}

impl State {
    pub fn new(
        data: PathBuf,
        channel: Channel,
        perf: Option<Perf>,
        source: Source,
        ad_block_at: Option<usize>,
    ) -> State {
        let db = Db::open(&data);
        let settings = db.settings();
        // Off where the settings can't be read, as the user may have turned
        // it off.
        let on = settings
            .as_ref()
            .is_ok_and(|settings| settings.share_usage_data);
        let settings = settings.unwrap_or_else(|error| {
            eprintln!("Wren could not read its settings: {error}");
            Settings::default()
        });
        let profiles = Profiles::new(&settings);
        let onboarding = Onboarding::new(&db);
        // The one place that notes the version: noting it forgets the last.
        let updated_from = db.note_version(updates::VERSION).unwrap_or_else(|error| {
            eprintln!("Wren could not note its version: {error}");
            None
        });
        let updates = Updates::new(updated_from.is_some());
        let analytics = Analytics::start(&db, &data, channel, perf.is_some(), on, updated_from);
        let tabs = Tabs::new(&db);
        State {
            ui_profile: RefCell::default(),
            pages: Pages::new(source),
            windows: Windows::default(),
            sidebar: Sidebar::new(&data),
            db,
            analytics,
            tabs,
            pins: Pins::default(),
            peeks: Peeks::default(),
            profiles,
            downloads: Downloads::default(),
            extensions: Extensions::new(ad_block_at),
            import: Import::default(),
            perf,
            quit_warning: QuitWarning::default(),
            recovery: Recovery::default(),
            tab_switcher: TabSwitcher::default(),
            commands: Commands::default(),
            onboarding,
            settings: SettingsState::default(),
            shortcuts: Shortcuts::default(),
            updates,
            visualiser: Visualiser::default(),
        }
    }

    // Opens the windows open at the last quit, or else the first window, then
    // the user's own Profile, the one Chromium starts with, and each profile
    // they wait for, with the tabs they had (windows/session.rs). Onboarding
    // comes first, until the user has been through it; it calls this again
    // once they have. A performance run has none. Before all of it, a database
    // that did not open is the user's to decide on (recovery.rs), which calls
    // this again too.
    pub(crate) fn start(self: &Rc<Self>, mt: MainThread) {
        if recovery::holds_start(self, mt) {
            return;
        }
        if self.perf.is_none() && !self.db.fell_back() && !self.db.onboarded() {
            commands::ready_for_onboarding(self);
            if !onboarding::open(self, mt) {
                eprintln!("Wren could not open onboarding.");
                mt.quit();
            }
            return;
        }
        commands::set_not_ready(self);
        crate::features::import::start();
        // The database has each profile, and the app a space, before anything
        // shows them. The list is read again once the first profile is open,
        // in case it was not filled yet.
        profiles::sync(self, &mt.profile_list());
        if !windows::open_saved(self, mt) {
            windows::open(self, mt, None);
        }
        if self.windows.len() == 0 {
            eprintln!("Wren made no web view.");
            return mt.quit();
        }
        updates::start(self, mt);
        tabs::unused::start(mt, self);
        analytics::start(mt, self);
        windows::mini_wren::take_key(self, mt);
        // Restoring from now, while the profile opens: the windows wait for
        // their Browsers, which a Mini Wren must not make first
        // (windows/mini_wren/from_apps.rs).
        windows::restore_started(self);
        let state = self.clone();
        mt.open_profile(None, move |result| match result {
            Ok(profile) => {
                if profiles::sync(&state, &mt.profile_list()) {
                    spaces::changed(&state);
                }
                // A kept window on a profile deleted since goes.
                windows::leave_gone_profiles(&state, mt);
                commands::update_main_menu(&state, mt);
                omnibox::pedals::set(mt);
                windows::restore_sessions(&state, mt, profile);
                windows::restore_finished(&state, mt);
                // Replay any Jump List / Dock menu commands received during cold start.
                commands::replay_pending(&state, mt);
                recovery::started(&state, mt);
            }
            Err(error) => {
                eprintln!("Wren opened no Profile: {error:?}");
                mt.quit();
            }
        });
    }
}

/// What kind of Wren-owned `PageWindow` a window is, for derived queries
/// across all open UI windows without keeping a duplicate reference list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PageKind {
    Browser,
    MiniWren,
    Settings,
    Onboarding,
    Visualiser,
}

/// Visits every open Wren `PageWindow` with its `PageKind`.
pub(crate) fn for_each_page_window(state: &State, mut visit: impl FnMut(PageKind, &PageWindow)) {
    for window in state.windows.all() {
        let kind = if window.is_mini_wren() {
            PageKind::MiniWren
        } else {
            PageKind::Browser
        };
        visit(kind, &window.page);
    }
    if let Some(page) = settings::window::current(state) {
        visit(PageKind::Settings, &page);
    }
    if let Some(page) = onboarding::window(state) {
        visit(PageKind::Onboarding, &page);
    }
    if let Some(page) = visualiser::window(state) {
        visit(PageKind::Visualiser, &page);
    }
}

/// Runs `action` on the `PageWindow` targeted by UI DevTools or Reload UI:
/// onboarding if open, else an active Settings window or visualiser, else
/// `key` or the tabbed window used last.
pub(crate) fn with_ui_devtools_page(
    state: &State,
    key: Option<&windows::BrowserWindow>,
    action: impl FnOnce(&PageWindow),
) {
    if let Some(page) = onboarding::window(state) {
        return action(&page);
    }
    let own = [settings::window::current(state), visualiser::window(state)];
    if let Some(page) = own.into_iter().flatten().find(|page| page.is_active()) {
        return action(&page);
    }
    let fallback;
    let window = match key {
        Some(window) => Some(window),
        None => {
            fallback = state.windows.last_used(windows::Kind::Tabbed);
            fallback.as_deref()
        }
    };
    if let Some(window) = window {
        action(&window.page);
    }
}
