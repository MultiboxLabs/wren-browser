// Windows' side of platform/updater.rs (deferred until a Windows updater is
// chosen).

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
