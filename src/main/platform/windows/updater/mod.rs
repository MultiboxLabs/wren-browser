// Windows' side of platform/updater.rs: Velopack, which installs Wren
// (scripts/bundle/velopack.ts), runs the installer's hooks (hooks.rs) and
// updates it. Only an installed copy has an updater: the `Wren\` folder `bun
// run build` makes has none, and Dev is never installed.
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
/// (docs/publishing.md, "Testing an update locally"). Debug builds only, as
/// whoever sets it chooses what a copy installs.
#[cfg(debug_assertions)]
const FEED_VARIABLE: &str = "WREN_UPDATE_URL";

/// The first check waits until the app has started.
const FIRST_CHECK: Duration = Duration::from_secs(10);
const CHECK_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);

/// Where the updater is. What it shows, an `UpdaterState`, is worked out
/// from this, so the two never disagree.
enum Phase {
    Idle,
    Checking,
    UpToDate,
    /// Found, to download once `download` is called: Automatic Updates is
    /// off.
    Found(Box<UpdateInfo>),
    Downloading {
        version: String,
        progress: Option<f32>,
    },
    /// Downloaded, to install as the app quits.
    Ready(VelopackAsset),
    Failed(String),
}

impl Phase {
    fn shown(&self) -> UpdaterState {
        match self {
            Phase::Idle => UpdaterState::Idle,
            Phase::Checking => UpdaterState::Checking,
            Phase::UpToDate => UpdaterState::UpToDate,
            Phase::Found(info) => UpdaterState::Available {
                version: info.TargetFullRelease.Version.clone(),
            },
            Phase::Downloading { version, progress } => UpdaterState::Downloading {
                version: version.clone(),
                progress: *progress,
            },
            Phase::Ready(asset) => UpdaterState::Ready {
                version: asset.Version.clone(),
            },
            Phase::Failed(message) => UpdaterState::Failed {
                message: message.clone(),
            },
        }
    }
}

struct Shared {
    mt: MainThread,
    options: Cell<UpdaterOptions>,
    /// Velopack's, for the channel `options` chose.
    manager: RefCell<UpdateManager>,
    /// Counts up each time `manager` changes channel. A check carries it, so
    /// an answer from the channel left is dropped.
    channel: Cell<u64>,
    phase: RefCell<Phase>,
    changed: Box<dyn Fn(&UpdaterState)>,
    /// A change is to be told.
    telling: Cell<bool>,
}

impl Shared {
    fn set(self: &Rc<Self>, phase: Phase) {
        let before = self.phase.replace(phase).shown();
        if before == self.phase.borrow().shown() {
            return;
        }
        // Told once the call the app is in is over, never inside it, and
        // once for all that changed in between.
        if !self.telling.replace(true) {
            let shared = Rc::downgrade(self);
            self.mt.later(move |_| {
                let Some(shared) = Weak::upgrade(&shared) else {
                    return;
                };
                shared.telling.set(false);
                let state = shared.phase.borrow().shown();
                (shared.changed)(&state);
            });
        }
    }

    /// Checks, unless a check or a download is under way, or an update waits.
    fn check(self: &Rc<Self>) {
        if !matches!(
            *self.phase.borrow(),
            Phase::Idle | Phase::UpToDate | Phase::Failed(_)
        ) {
            return;
        }
        self.set(Phase::Checking);
        let manager = self.manager.borrow().clone();
        let channel = self.channel.get();
        let shared = MainOnce::new(Rc::downgrade(self));
        std::thread::spawn(move || {
            let found = match manager.check_for_updates() {
                Ok(UpdateCheck::UpdateAvailable(info)) => Ok(Some(info)),
                Ok(UpdateCheck::NoUpdateAvailable | UpdateCheck::RemoteIsEmpty) => Ok(None),
                Err(error) => Err(error.to_string()),
            };
            let _ = wren::post_to_main_thread(move |_| {
                if let Some(shared) = shared.take().and_then(|shared| shared.upgrade()) {
                    shared.checked(channel, found);
                }
            });
        });
    }

    fn checked(self: &Rc<Self>, channel: u64, found: Result<Option<Box<UpdateInfo>>, String>) {
        if channel != self.channel.get() {
            // Settings changed channel while it checked: ask the new one.
            self.set(Phase::Idle);
            self.check();
            return;
        }
        match found {
            Ok(Some(info)) if self.options.get().automatic => self.begin_download(info),
            Ok(Some(info)) => self.set(Phase::Found(info)),
            Ok(None) => self.set(Phase::UpToDate),
            Err(message) => self.set(Phase::Failed(message)),
        }
    }

    /// Downloads the update found, if one waits.
    fn download(self: &Rc<Self>) {
        let info = match &*self.phase.borrow() {
            Phase::Found(info) => info.clone(),
            _ => return,
        };
        self.begin_download(info);
    }

    fn begin_download(self: &Rc<Self>, info: Box<UpdateInfo>) {
        self.set(Phase::Downloading {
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
        let version = match &*self.phase.borrow() {
            Phase::Downloading { version, .. } => version.clone(),
            _ => return,
        };
        self.set(Phase::Downloading {
            version,
            progress: Some(fraction(percent)),
        });
    }

    fn downloaded(self: &Rc<Self>, ready: Result<VelopackAsset, String>) {
        self.set(match ready {
            Ok(asset) => Phase::Ready(asset),
            Err(message) => Phase::Failed(message),
        });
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
        let phase = match manager.get_update_pending_restart() {
            Some(asset) => Phase::Ready(asset),
            None => Phase::Idle,
        };
        let shared = Rc::new(Shared {
            mt,
            options: Cell::new(options),
            manager: RefCell::new(manager),
            channel: Cell::new(0),
            phase: RefCell::new(phase),
            changed,
            telling: Cell::new(false),
        });
        schedule(&shared, FIRST_CHECK);
        Some(Updater { shared })
    }

    pub fn state(&self) -> UpdaterState {
        self.shared.phase.borrow().shown()
    }

    pub fn set_options(&self, options: UpdaterOptions) {
        let shared = &self.shared;
        let before = shared.options.replace(options);
        if options.beta != before.beta {
            match manager(options) {
                Ok(manager) => {
                    *shared.manager.borrow_mut() = manager;
                    shared.channel.set(shared.channel.get() + 1);
                    // An update found on the channel left and not yet
                    // downloading is dropped, so leaving Beta starts no
                    // beta's download. One downloading or downloaded
                    // already stays, and installs as the app quits.
                    if matches!(*shared.phase.borrow(), Phase::Found(_)) {
                        shared.set(Phase::Idle);
                        shared.check();
                    }
                }
                Err(error) => eprintln!("Wren's updater could not change channel: {error}"),
            }
        }
        // Turned on while an update waits to download: it downloads.
        if options.automatic {
            shared.download();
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
        let asset = match &*self.shared.phase.borrow() {
            Phase::Ready(asset) => asset.clone(),
            _ => return,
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
    let url = feed_url();
    let channel = if options.beta { "beta" } else { "stable" };
    let options = UpdateOptions {
        ExplicitChannel: Some(channel.to_owned()),
        ..UpdateOptions::default()
    };
    UpdateManager::new(Feed::new(&url), Some(options), None)
}

fn feed_url() -> String {
    #[cfg(debug_assertions)]
    if let Ok(url) = std::env::var(FEED_VARIABLE) {
        return url;
    }
    FEED.to_owned()
}

/// How far a download is, from Velopack's percent.
fn fraction(percent: i16) -> f32 {
    f32::from(percent.clamp(0, 100)) / 100.0
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use velopack::VelopackAssetFeed;
    use velopack::bundle::Manifest;
    use velopack::locator::VelopackLocatorConfig;
    use velopack::sources::UpdateSource;

    use super::*;

    #[test]
    fn velopack_percent_is_a_fraction_of_the_download() {
        assert_eq!(fraction(0), 0.0);
        assert_eq!(fraction(35), 0.35);
        assert_eq!(fraction(100), 1.0);
        assert_eq!(fraction(-1), 0.0);
        assert_eq!(fraction(140), 1.0);
    }

    /// The versions `bun run publish` writes (scripts/publish/release.ts)
    /// sort as Velopack compares them, by semver: a beta's number as a
    /// number, and a release after its betas.
    #[test]
    fn velopack_takes_the_newest_version_publish_writes() {
        let feed = ["1.1.0", "1.2.0-beta.9", "1.2.0-beta.10"];
        assert_eq!(
            offered("1.2.0-beta.9", &feed).as_deref(),
            Some("1.2.0-beta.10")
        );
        let feed = ["1.2.0-beta.9", "1.2.0-beta.10", "1.2.0"];
        assert_eq!(offered("1.2.0-beta.10", &feed).as_deref(), Some("1.2.0"));
        assert_eq!(offered("1.2.0", &feed), None);
    }

    /// The version Velopack offers a copy on `installed`, from a feed of full
    /// packages of `versions`.
    fn offered(installed: &str, versions: &[&str]) -> Option<String> {
        struct Fixed(VelopackAssetFeed);
        impl UpdateSource for Fixed {
            fn get_release_feed(
                &self,
                _: &str,
                _: &Manifest,
                _: &str,
            ) -> Result<VelopackAssetFeed, velopack::Error> {
                Ok(self.0.clone())
            }
            fn download_release_entry(
                &self,
                _: &VelopackAsset,
                _: &Path,
                _: Option<mpsc::Sender<i16>>,
            ) -> Result<(), velopack::Error> {
                unreachable!("the test only checks")
            }
        }

        // An install as Velopack finds one: Update.exe, and the current
        // package's manifest.
        let root =
            std::env::temp_dir().join(format!("wren-velopack-{}-{installed}", std::process::id()));
        let current = root.join("current");
        std::fs::create_dir_all(&current).unwrap();
        std::fs::write(root.join("Update.exe"), "").unwrap();
        let manifest = current.join("sq.version");
        std::fs::write(
            &manifest,
            format!(
                "<package><metadata><id>dev.multibox.wren</id><version>{installed}</version>\
                 <mainExe>Wren.exe</mainExe></metadata></package>"
            ),
        )
        .unwrap();
        let locator = VelopackLocatorConfig {
            RootAppDir: root.clone(),
            UpdateExePath: root.join("Update.exe"),
            PackagesDir: root.join("packages"),
            ManifestPath: manifest,
            CurrentBinaryDir: current,
            IsPortable: false,
        };
        let feed = VelopackAssetFeed {
            Assets: versions
                .iter()
                .map(|version| VelopackAsset {
                    PackageId: "dev.multibox.wren".into(),
                    Version: (*version).into(),
                    Type: "Full".into(),
                    FileName: format!("Wren-{version}-full.nupkg"),
                    ..VelopackAsset::default()
                })
                .collect(),
        };
        let options = UpdateOptions {
            ExplicitChannel: Some("beta".into()),
            ..UpdateOptions::default()
        };
        let manager = UpdateManager::new(Fixed(feed), Some(options), Some(locator)).unwrap();
        let check = manager.check_for_updates().unwrap();
        std::fs::remove_dir_all(&root).unwrap();
        match check {
            UpdateCheck::UpdateAvailable(info) => Some(info.TargetFullRelease.Version),
            UpdateCheck::NoUpdateAvailable | UpdateCheck::RemoteIsEmpty => None,
        }
    }
}
