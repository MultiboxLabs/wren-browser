// The core: the app's state (`State`) and startup, here; Wren Runtime's
// callbacks (callbacks.rs); the main menu's commands (commands.rs); which
// release channel this build is (channel.rs); carrying main-thread values
// across worker threads (main_thread.rs); and the UI's text
// (strings.rs, generated from src/strings/ by scripts/strings.ts). A callback or a command
// finds the part an event is for and calls it. What happens then is the
// part's to decide.

mod callbacks;
pub mod channel;
mod commands;
pub mod main_thread;
#[rustfmt::skip]
pub mod strings;

pub use callbacks::Wren;
pub(crate) use commands::menu_command as run_menu_command;

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

use wren::{DefaultBrowserState, MainThread, Profile};

use channel::Channel;

use crate::analytics::Analytics;
use crate::db::Db;
use crate::downloads::Downloads;
use crate::extensions::Extensions;
use crate::import::Import;
use crate::ipc::{self, DownloadsShelf, ProfileMove, TabSwitcher};
use crate::menus;
use crate::onboarding;
use crate::pages::{Pages, Source};
use crate::peeks::Peeks;
use crate::perf::Perf;
use crate::pins::Pins;
use crate::platform::PageWindow;
use crate::profiles::Profiles;
use crate::shortcuts::Shortcuts;
use crate::sidebar::Sidebar;
use crate::spaces;
use crate::tabs::{self, Tabs};
use crate::updates::{self, Updates};
use crate::windows::mini_wren::MiniWrens;
use crate::windows::{self, DevTools, Windows};

// What the app holds, shared with the closures it hands Wren.
pub struct State {
    // The pages', not the user's.
    pub(crate) ui_profile: RefCell<Option<Profile>>,
    /// What the pages serve (`pages/`): files, icons and tab previews.
    pub pages: Pages,
    /// The windows of Chromium's undocked DevTools (windows/devtools.rs).
    pub devtools: DevTools,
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
    /// Profiles whose last session is being restored (windows/session.rs).
    pub(crate) restoring: Cell<u32>,
    /// The sidebar's performance run, if this is one.
    pub perf: Option<Perf>,
    /// The warning before quitting a window's page shows (ipc/quit.rs).
    pub quit_prompt: RefCell<Option<ipc::OpenQuitPrompt>>,
    /// The tab switcher, while ⌃ is held, and what hears its keys
    /// (ipc/tab_switcher.rs).
    pub tab_switcher: TabSwitcher,
    /// The window whose shelf shows for Chromium's download bubble
    /// (ipc/downloads.rs).
    pub downloads_shelf: DownloadsShelf,
    /// Pending cross-profile tab move confirmations by window
    /// (ipc/profile_move.rs).
    pub profile_move: ProfileMove,
    /// Active custom context menu overlay on Windows (ipc/context_menu/windows.rs).
    #[cfg(not(target_os = "macos"))]
    pub context_menu: ipc::OpenContextMenu,
    /// Early Jump List / Dock menu commands fired before `ui_profile` finishes
    /// loading on a cold launch (app/callbacks.rs).
    pub(crate) pending_menu_commands: RefCell<Vec<String>>,
    /// The onboarding window, while the user goes through it, before the
    /// app starts (onboarding.rs).
    pub(crate) onboarding: RefCell<Option<Rc<PageWindow>>>,
    /// The Settings window, while it is open (settings/window.rs).
    pub(crate) settings_window: RefCell<Option<Rc<PageWindow>>>,
    /// What the main menu has the window in front allow, as it was set last
    /// (menus/main_menu.rs).
    pub(crate) menu_front: Cell<menus::Front>,
    /// The keys Wren runs, as the main menu set them last (shortcuts/).
    pub(crate) shortcuts: Shortcuts,
    /// What Mini Wren keeps: its key, the ones asked for before the app
    /// could open them, and the app each goes back to
    /// (windows/mini_wren/from_apps.rs).
    pub(crate) mini_wrens: MiniWrens,
    /// The app's own updates (updates.rs).
    pub updates: Updates,
    /// The pages to open in new tabs, held until the window the user
    /// browses in has its Browser (windows/held_tabs.rs).
    pub(crate) held_tabs: RefCell<Vec<String>>,
    /// Whether Wren is the default browser, as macOS said last; none before
    /// it says (settings/).
    pub(crate) default_browser: Cell<Option<DefaultBrowserState>>,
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
        State {
            ui_profile: RefCell::default(),
            pages: Pages::new(source),
            devtools: DevTools::default(),
            windows: Windows::default(),
            sidebar: Sidebar::new(&data),
            db,
            analytics,
            tabs: Tabs::default(),
            pins: Pins::default(),
            peeks: Peeks::default(),
            profiles,
            downloads: Downloads::default(),
            extensions: Extensions::new(ad_block_at),
            import: Import::default(),
            restoring: Cell::new(0),
            perf,
            quit_prompt: RefCell::default(),
            tab_switcher: TabSwitcher::default(),
            downloads_shelf: DownloadsShelf::default(),
            profile_move: ProfileMove::default(),
            #[cfg(not(target_os = "macos"))]
            context_menu: ipc::OpenContextMenu::default(),
            pending_menu_commands: RefCell::default(),
            onboarding: RefCell::default(),
            settings_window: RefCell::default(),
            menu_front: Cell::new(menus::Front {
                switching: true,
                blocked: false,
                mini_wren: false,
                peek: false,
                back: false,
            }),
            shortcuts: Shortcuts::default(),
            mini_wrens: MiniWrens::default(),
            updates,
            held_tabs: RefCell::default(),
            default_browser: Cell::default(),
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
