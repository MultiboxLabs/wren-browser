// The app's own updates, by the platform's updater (Sparkle on macOS,
// Velopack on Windows). It checks on a schedule of its own and draws
// nothing of its own: what it is doing is an `UpdaterState`, which the app
// shows (updates.rs).

use std::cell::Cell;
use std::rc::{Rc, Weak};

use serde::Serialize;
use ts_rs::TS;
use wren::MainThread;

use super::current;

/// What the updater is doing.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(tag = "phase", rename_all = "camelCase")]
pub enum UpdaterState {
    /// Nothing yet.
    Idle,
    Checking,
    /// Found, to download once `download` is called: Automatic Updates is
    /// off.
    Available {
        version: String,
    },
    /// Downloading, or unpacking, with how far it is from 0 to 1 if known.
    Downloading {
        version: String,
        progress: Option<f32>,
    },
    /// Downloaded, to install as the app quits (`install_as_app_quits`).
    Ready {
        version: String,
    },
    UpToDate,
    /// The check or the download failed, with what went wrong.
    Failed {
        // Settings shows a localised error. Keep the platform's message in the main process.
        #[serde(skip)]
        message: String,
    },
}

/// What the user chose in Settings.
#[derive(Clone, Copy, Debug)]
pub struct UpdaterOptions {
    /// Downloads what it finds, without asking.
    pub automatic: bool,
    /// Takes beta versions too.
    pub beta: bool,
}

/// Windows: what the installer asks of this launch. A launch that runs one of
/// Velopack's hooks (installed, updated, uninstalling) ends here, before
/// Wren_Main, and the process exits. Any other launch returns, for the app to
/// start. Call it first, before anything else the app does.
pub fn windows_installer_hooks() {
    current::updater::windows_installer_hooks();
}

pub struct Updater(current::updater::Updater);

impl Updater {
    /// The updater, started, or none if this copy can't update: it has no
    /// feed, or the platform's updater is missing or didn't install it.
    /// `changed` hears each new state, and is never called from inside a
    /// call to the updater.
    pub fn start(
        mt: MainThread,
        options: UpdaterOptions,
        changed: Box<dyn Fn(&UpdaterState)>,
    ) -> Option<Updater> {
        current::updater::Updater::start(mt, options, changed).map(Updater)
    }

    pub fn state(&self) -> UpdaterState {
        self.0.state()
    }

    pub fn set_options(&self, options: UpdaterOptions) {
        self.0.set_options(options);
    }

    /// Checks for an update, unless it is busy or one waits. `asked`: the
    /// user asked, by Check for Updates….
    pub fn check(&self, asked: bool) {
        self.0.check(asked);
    }

    /// Downloads the update found (`UpdaterState::Available`).
    pub fn download(&self) {
        self.0.download();
    }

    /// Installs the update that is ready once the app has quit, and with
    /// `relaunch`, launches the app again. Only as the quit is committed
    /// (`App::quit_committed`), and with `relaunch` only once the relaunch is
    /// the app's. Nothing if no update is ready.
    pub fn install_as_app_quits(&self, relaunch: bool) {
        self.0.install_as_app_quits(relaunch);
    }
}

/// Coalesces state notifications onto a later turn of the main thread, so
/// `changed` never runs inside an updater callback and bursts (such as
/// download progress) notify once with the latest state.
pub(super) struct Notifier {
    mt: MainThread,
    changed: Rc<dyn Fn(&UpdaterState)>,
    pending: Rc<Cell<bool>>,
}

impl Notifier {
    pub(super) fn new(mt: MainThread, changed: Box<dyn Fn(&UpdaterState)>) -> Self {
        Self {
            mt,
            changed: Rc::from(changed),
            pending: Rc::new(Cell::new(false)),
        }
    }

    pub(super) fn schedule<T: 'static>(
        &self,
        owner: &Rc<T>,
        current: impl Fn(&T) -> UpdaterState + 'static,
    ) {
        if self.pending.replace(true) {
            return;
        }
        let owner = Rc::downgrade(owner);
        let pending = self.pending.clone();
        let changed = self.changed.clone();
        self.mt.later(move |_| {
            let Some(owner) = Weak::upgrade(&owner) else {
                return;
            };
            pending.set(false);
            let state = current(&owner);
            changed(&state);
        });
    }
}
