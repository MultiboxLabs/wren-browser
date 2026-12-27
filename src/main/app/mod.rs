// The core: the app's state (`State`) and startup, here; Wren Runtime's
// callbacks (callbacks.rs); the main menu's commands (commands.rs); which
// release channel this build is (channel.rs); carrying main-thread values
// across worker threads (main_thread.rs); and the UI's text
// (strings.rs, generated from src/strings/ by scripts/generate/strings.ts). A
// callback or a command finds the part an event is for and calls it. What
// happens then is the part's to decide.

mod callbacks;
pub mod channel;
pub(crate) mod commands;
pub mod main_thread;
#[rustfmt::skip]
pub mod strings;

pub use callbacks::Wren;

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

use wren::{MainThread, Profile};

use channel::Channel;

use crate::analytics::Analytics;
use crate::db::{Db, LayoutMode};
use crate::downloads::Downloads;
use crate::extensions::Extensions;
use crate::import::Import;
use crate::menus;
use crate::onboarding::{self, Onboarding};
use crate::pages::{Pages, Source};
use crate::peeks::Peeks;
use crate::perf::Perf;
use crate::pins::Pins;
use crate::platform::PageWindow;
use crate::profiles::Profiles;
use crate::quit_warning::QuitWarning;
use crate::settings::{self, SettingsState};
use crate::shortcuts::Shortcuts;
use crate::sidebar::Sidebar;
use crate::spaces;
use crate::tab_switcher::TabSwitcher;
use crate::tabs::{self, Tabs};
use crate::updates::{self, Updates};
use crate::windows::{self, Layout, Windows};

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
    /// What `tabs/` keeps: roles, placeholders, previews, divider drag, input
    /// locks and pending close counts (tabs/).
    pub tabs: Tabs,
    /// What `pins/` keeps: cached rows of open pins (pins/).
    pub pins: Pins,
    /// The peeks in front of pins' tabs (peeks/).
    pub peeks: Peeks,
    /// What `profiles/` keeps: filling settings and loaded profiles (profiles/).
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
    /// The tab switcher, while it is open, and what hears the keys that end it
    /// (tab_switcher.rs).
    pub tab_switcher: TabSwitcher,
    /// Main menu commands that arrived before `ui_profile` loaded (such as
    /// one from the Windows taskbar Jump List on a cold launch), plus any
    /// non-Quit command arriving behind them before replay. `start` replays
    /// them once the startup profile opens, and onboarding clears them.
    pub(crate) pending_menu_commands: RefCell<Vec<String>>,
    /// The onboarding window, while the user goes through it (onboarding.rs).
    pub onboarding: Onboarding,
    /// What `settings/` keeps: the Settings window and last known default
    /// browser state (settings/).
    pub settings: SettingsState,
    /// What the main menu has the window in front allow, as it was set last
    /// (menus/main_menu/).
    pub(crate) menu_front: Cell<menus::Front>,
    /// The keys Wren runs, as the main menu set them last (shortcuts/).
    pub(crate) shortcuts: Shortcuts,
    /// The app's own updates (updates.rs).
    pub updates: Updates,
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
        let settings = db.settings().unwrap_or_default();
        let profiles = Profiles::new(&settings);
        let on = settings.share_usage_data;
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
            tab_switcher: TabSwitcher::default(),
            pending_menu_commands: RefCell::default(),
            onboarding: Onboarding::default(),
            settings: SettingsState::default(),
            menu_front: Cell::new(menus::Front {
                switching: true,
                blocked: false,
                mini_wren: false,
                peek: false,
                back: false,
                layout: Layout::of(LayoutMode::default()),
            }),
            shortcuts: Shortcuts::default(),
            updates,
        }
    }

    // Opens the windows open at the last quit, or else the first window, then
    // the user's own Profile, the one Chromium starts with, and each profile
    // they wait for, with the tabs they had (windows/session.rs). Onboarding
    // comes first, until the user has been through it; it calls this again
    // once they have. A performance run has none.
    pub(crate) fn start(self: &Rc<Self>, mt: MainThread) {
        if self.perf.is_none() && !self.db.onboarded() {
            self.pending_menu_commands.borrow_mut().clear();
            if !onboarding::open(self, mt) {
                eprintln!("Wren could not open onboarding.");
                mt.quit();
            }
            return;
        }
        // The database has each profile, and the app a space, before anything
        // shows them. The list is read again once the first profile is open,
        // in case it was not filled yet.
        self.db.sync_profiles(&mt.profile_list());
        if !windows::open_saved(self, mt) {
            windows::open(self, mt, None);
        }
        if self.windows.len() == 0 {
            eprintln!("Wren made no web view.");
            return mt.quit();
        }
        self.updates.start(self, mt);
        tabs::archive::start(mt, self);
        windows::mini_wren::take_key(self, mt);
        // Restoring from now, while the profile opens: the windows wait for
        // their Browsers, which a Mini Wren must not make first
        // (windows/mini_wren/from_apps.rs).
        windows::restore_started(self);
        let state = self.clone();
        mt.open_profile(None, move |result| match result {
            Ok(profile) => {
                if state.db.sync_profiles(&mt.profile_list()) {
                    spaces::changed(&state);
                }
                // A kept window on a profile deleted since goes.
                windows::leave_gone_profiles(&state, mt);
                menus::update_main_menu(&state, mt);
                windows::restore_sessions(&state, mt, profile);
                windows::restore_finished(&state, mt);
                // Replay any Jump List / Dock menu commands received during cold start.
                let pending = std::mem::take(&mut *state.pending_menu_commands.borrow_mut());
                for id in pending {
                    commands::menu_command(&state, mt, &id, None);
                }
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
}

/// Runs `action` on the `PageWindow` targeted by UI DevTools or Reload UI:
/// onboarding if open, else an active Settings window, else `key` or the
/// tabbed window used last.
pub(crate) fn with_ui_devtools_page(
    state: &State,
    key: Option<&windows::BrowserWindow>,
    action: impl FnOnce(&PageWindow),
) {
    if let Some(page) = onboarding::window(state) {
        return action(&page);
    }
    if let Some(page) = settings::window::current(state).filter(|page| page.is_active()) {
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
