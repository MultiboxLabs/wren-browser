// Windows' side of platform/updater.rs: Velopack, which installs Wren
// (scripts/velopack.ts), runs the installer's hooks (hooks.rs) and updates
// it. Only an installed copy has an updater: the `Wren\` folder `bun run
// build` makes has none, and Dev is never installed.
//
// Velopack's calls block, so each check and download runs on a thread of
// its own and its result comes back to the main thread. It checks a little
// after the app starts and once a day after that, on the channel Settings
// chose (`stable` or `beta`, the feed's two files). An update downloaded
// waits in Velopack's packages folder. It installs only as the app quits:
// Velopack's `Update.exe` waits for this process to end, swaps the app's
// folder for the new version's, and launches it if the app was
// relaunching.

mod feed;
mod hooks;

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::sync::mpsc;
use std::time::Duration;

use velopack::{UpdateCheck, UpdateInfo, UpdateManager, UpdateOptions, VelopackAsset};
use wren::MainThread;

use self::feed::Feed;
use crate::app::main_thread::{MainHandle, MainOnce};
use crate::platform::{UpdaterOptions, UpdaterState};

pub use self::hooks::windows_installer_hooks;

/// The folder that holds the feeds, which the site builds from its list of
/// releases.
const FEED: &str = "https://wrenbrowser.com/updates/windows-x64/";

/// Points the updater at another feed, to test against one's own
/// (docs/publishing.md, "Testing an update locally").
const FEED_VARIABLE: &str = "WREN_UPDATE_URL";

/// The first check waits until the app has started.
const FIRST_CHECK: Duration = Duration::from_secs(10);
const CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);

struct Shared {
    mt: MainThread,
    options: Cell<UpdaterOptions>,
    /// Velopack's, for the channel `options` chose.
    manager: RefCell<UpdateManager>,
    state: RefCell<UpdaterState>,
    /// A check or a download is under way.
    busy: Cell<bool>,
    /// The update found, until `download`.
    found: RefCell<Option<UpdateInfo>>,
    /// The update downloaded, to install as the app quits.
    ready: RefCell<Option<VelopackAsset>>,
    changed: Box<dyn Fn(&UpdaterState)>,
    /// A change is to be told.
    telling: Cell<bool>,
}

impl Shared {
    fn set(self: &Rc<Self>, state: UpdaterState) {
        if *self.state.borrow() == state {
            return;
        }
        *self.state.borrow_mut() = state;
        // Told once the call the app is in is over, never inside it, and
        // once for all that changed in between.
        if !self.telling.replace(true) {
            let shared = Rc::downgrade(self);
            self.mt.later(move |_| {
                let Some(shared) = Weak::upgrade(&shared) else {
                    return;
                };
                shared.telling.set(false);
                let state = shared.state.borrow().clone();
                (shared.changed)(&state);
            });
        }
    }

    fn check(self: &Rc<Self>) {
        if self.busy.get() || self.found.borrow().is_some() || self.ready.borrow().is_some() {
            return;
        }
        self.busy.set(true);
        self.set(UpdaterState::Checking);
        let manager = self.manager.borrow().clone();
        let shared = MainOnce::new(Rc::downgrade(self));
        std::thread::spawn(move || {
            let found = match manager.check_for_updates() {
                Ok(UpdateCheck::UpdateAvailable(info)) => Ok(Some(*info)),
                Ok(UpdateCheck::NoUpdateAvailable | UpdateCheck::RemoteIsEmpty) => Ok(None),
                Err(error) => Err(error.to_string()),
            };
            let _ = wren::post_to_main_thread(move |_| {
                if let Some(shared) = shared.take().and_then(|shared| shared.upgrade()) {
                    shared.checked(found);
                }
            });
        });
    }

    fn checked(self: &Rc<Self>, found: Result<Option<UpdateInfo>, String>) {
        self.busy.set(false);
        match found {
            Ok(Some(info)) => {
                let version = info.TargetFullRelease.Version.clone();
                *self.found.borrow_mut() = Some(info);
                if self.options.get().automatic {
                    self.download();
                } else {
                    self.set(UpdaterState::Available { version });
                }
            }
            Ok(None) => self.set(UpdaterState::UpToDate),
            Err(message) => self.set(UpdaterState::Failed { message }),
        }
    }

    fn download(self: &Rc<Self>) {
        let Some(info) = self.found.borrow_mut().take() else {
            return;
        };
        self.busy.set(true);
        self.set(UpdaterState::Downloading {
            version: info.TargetFullRelease.Version.clone(),
            progress: None,
        });
        let manager = self.manager.borrow().clone();
        let shared = MainHandle::new(Rc::downgrade(self));
        std::thread::spawn(move || {
            let (sender, percents) = mpsc::channel();
            let download = std::thread::spawn(move || {
                manager
                    .download_updates(&info, Some(sender))
                    .map(|()| info.TargetFullRelease)
                    .map_err(|error| error.to_string())
            });
            // Velopack sends how far it is, in steps of 5%, until the
            // download returns and drops its sender.
            for percent in percents {
                let shared = shared.clone();
                let _ = wren::post_to_main_thread(move |_| {
                    if let Some(shared) = shared.get().and_then(Weak::upgrade) {
                        shared.progressed(percent);
                    }
                });
            }
            let ready = download
                .join()
                .unwrap_or_else(|_| Err("The download stopped.".into()));
            let _ = wren::post_to_main_thread(move |_| {
                if let Some(shared) = shared.get().and_then(Weak::upgrade) {
                    shared.downloaded(ready);
                }
            });
        });
    }

    fn progressed(self: &Rc<Self>, percent: i16) {
        let version = match &*self.state.borrow() {
            UpdaterState::Downloading { version, .. } => version.clone(),
            _ => return,
        };
        self.set(UpdaterState::Downloading {
            version,
            progress: Some(fraction(percent)),
        });
    }

    fn downloaded(self: &Rc<Self>, ready: Result<VelopackAsset, String>) {
        self.busy.set(false);
        match ready {
            Ok(asset) => {
                let version = asset.Version.clone();
                *self.ready.borrow_mut() = Some(asset);
                self.set(UpdaterState::Ready { version });
            }
            Err(message) => self.set(UpdaterState::Failed { message }),
        }
    }
}

pub struct Updater {
    shared: Rc<Shared>,
}

impl Updater {
    pub fn start(
        mt: MainThread,
        options: UpdaterOptions,
        changed: Box<dyn Fn(&UpdaterState)>,
    ) -> Option<Updater> {
        // Fails for a copy Velopack didn't install.
        let manager = manager(options).ok()?;
        // Downloaded before an earlier quit that didn't install it.
        let ready = manager.get_update_pending_restart();
        let state = match &ready {
            Some(asset) => UpdaterState::Ready {
                version: asset.Version.clone(),
            },
            None => UpdaterState::Idle,
        };
        let shared = Rc::new(Shared {
            mt,
            options: Cell::new(options),
            manager: RefCell::new(manager),
            state: RefCell::new(state),
            busy: Cell::new(false),
            found: RefCell::default(),
            ready: RefCell::new(ready),
            changed,
            telling: Cell::new(false),
        });
        schedule(&shared, FIRST_CHECK);
        Some(Updater { shared })
    }

    pub fn state(&self) -> UpdaterState {
        self.shared.state.borrow().clone()
    }

    pub fn set_options(&self, options: UpdaterOptions) {
        let before = self.shared.options.replace(options);
        if options.beta != before.beta {
            match manager(options) {
                Ok(manager) => *self.shared.manager.borrow_mut() = manager,
                Err(error) => eprintln!("Wren's updater could not change channel: {error}"),
            }
            // An update found on the other channel, not yet downloaded, is
            // dropped, so leaving Beta never downloads a beta.
            if self.shared.found.borrow_mut().take().is_some() {
                self.shared.check();
            }
        }
        // Turned on while an update waits to download: it downloads.
        if options.automatic {
            self.shared.download();
        }
    }

    /// Every check is the same to Velopack, whoever asks.
    pub fn check(&self, _asked: bool) {
        self.shared.check();
    }

    pub fn download(&self) {
        self.shared.download();
    }

    pub fn install_as_app_quits(&self, relaunch: bool) {
        let Some(asset) = self.shared.ready.borrow_mut().take() else {
            return;
        };
        // Silent: the app's windows are gone, and nothing asks anything.
        let manager = self.shared.manager.borrow();
        if let Err(error) =
            manager.wait_exit_then_apply_updates(&asset, true, relaunch, std::iter::empty::<&str>())
        {
            eprintln!("Wren could not install its update: {error}");
        }
    }
}

// Checks after `delay`, then once a day for as long as the updater lives.
fn schedule(shared: &Rc<Shared>, delay: Duration) {
    let weak = Rc::downgrade(shared);
    shared.mt.after(delay, move |_| {
        if let Some(shared) = weak.upgrade() {
            shared.check();
            schedule(&shared, CHECK_INTERVAL);
        }
    });
}

// Velopack's, for the copy that runs and the channel `options` chose. The
// stable feed has only stable releases, and the beta feed has both. Neither
// goes back to an older version, so leaving Beta waits for Stable to pass it.
fn manager(options: UpdaterOptions) -> Result<UpdateManager, velopack::Error> {
    let url = std::env::var(FEED_VARIABLE).unwrap_or_else(|_| FEED.to_owned());
    let channel = if options.beta { "beta" } else { "stable" };
    let options = UpdateOptions {
        ExplicitChannel: Some(channel.to_owned()),
        ..UpdateOptions::default()
    };
    UpdateManager::new(Feed::new(&url), Some(options), None)
}

/// How far a download is, from Velopack's percent.
fn fraction(percent: i16) -> f32 {
    f32::from(percent.clamp(0, 100)) / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn velopack_percent_is_a_fraction_of_the_download() {
        assert_eq!(fraction(0), 0.0);
        assert_eq!(fraction(35), 0.35);
        assert_eq!(fraction(100), 1.0);
        assert_eq!(fraction(-1), 0.0);
        assert_eq!(fraction(140), 1.0);
    }
}
