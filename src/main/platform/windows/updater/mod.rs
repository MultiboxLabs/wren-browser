// Windows' side of platform/updater.rs: Velopack, which installs Wren
// (scripts/velopack.ts) and runs the installer's hooks (hooks.rs). No
// updater yet: `start` answers None, as a build with no updater does, until
// the Windows updater lands (.agent/plans/windows-updater.md, stage 2).

mod hooks;

use wren::MainThread;

use crate::platform::{UpdaterOptions, UpdaterState};

pub use self::hooks::windows_installer_hooks;

pub enum Updater {}

impl Updater {
    pub fn start(
        _mt: MainThread,
        _options: UpdaterOptions,
        _changed: Box<dyn Fn(&UpdaterState)>,
    ) -> Option<Updater> {
        None
    }

    pub fn state(&self) -> UpdaterState {
        match *self {}
    }

    pub fn set_options(&self, _options: UpdaterOptions) {
        match *self {}
    }

    pub fn check(&self, _asked: bool) {
        match *self {}
    }

    pub fn download(&self) {
        match *self {}
    }

    pub fn install_and_relaunch(&self) -> bool {
        match *self {}
    }
}
