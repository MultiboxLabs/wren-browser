// Windows' side of platform/updater.rs. None here yet: `start` answers
// None, as a build with no updater does, until Windows has one ("Windows
// auto-updater" in WINDOWS_CHECKLIST.md).

use wren::MainThread;

use crate::platform::{UpdaterOptions, UpdaterState};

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
