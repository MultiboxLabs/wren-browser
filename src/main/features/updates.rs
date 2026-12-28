// The app's updates. The platform's updater (platform/updater.rs) checks
// and downloads. Settings, Chromium's About page and each window's update
// card show what it is doing. This answers Check for Updates…
// and, as the app quits, has the updater install the update, handing it the
// relaunch, so it launches the app again once it has. It is also told, as
// the app starts, whether the version is new since the last run, which the
// windows show.
//
// A download shows in the card only when the card offered the update, or
// the user asked by Check for Updates…: with Automatic Updates on, updates
// download out of sight, and the card shows once one is ready.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::{Rc, Weak};

use serde::Serialize;
use ts_rs::TS;
use wren::{MainThread, UpdateState, UpdateStatus};

use crate::app::State;
use crate::db::Settings;
use crate::features::analytics::{self, Event, UpdateStage};
use crate::features::commands;
use crate::features::popovers::toasts::{self, OwnToast};
use crate::features::windows::{Kind, WindowId};
use crate::ipc;
use crate::platform::{Updater, UpdaterOptions, UpdaterState};

/// The version that runs: `Cargo.toml`'s, which a release sets along with the
/// manifests' (scripts/publish.ts).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Where the update is, as the card shows it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "UpdatePhase")]
pub enum Phase {
    /// Nothing to show.
    None,
    /// Found, to download.
    Available,
    Downloading,
    /// Downloaded, to install as the app restarts or quits.
    Ready,
}

/// The update, as the card shows it.
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "UpdateShown")]
pub struct Shown {
    pub phase: Phase,
    /// The new version, from "available" on.
    pub version: Option<String>,
    /// "downloading": done so far, from 0 to 1, or null while it is not known.
    pub progress: Option<f32>,
    /// The version just installed, until its card is closed.
    pub installed: Option<String>,
}

/// Settings shows the running version and follows checks and background
/// downloads even when the browser window has no card to show.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    current: &'static str,
    /// Null when this build has no updater.
    status: Option<UpdaterState>,
}

#[derive(Default)]
pub struct Updates {
    updater: RefCell<Option<Rc<Updater>>>,
    installed: RefCell<Option<String>>,
    /// The download under way shows in the card.
    shown: Cell<bool>,
    /// The last state heard was of a download, so a failure now is its.
    downloading: Cell<bool>,
    /// The window Check for Updates… was chosen in, until the check ends.
    asked: Cell<Option<WindowId>>,
    /// The windows that opened with the app, on a version just installed:
    /// each plays what it shows of it once (features/window/updated.tsx).
    sweeps: RefCell<HashSet<WindowId>>,
}

impl Updates {
    /// `installed`: this version is new since the last run (a first run has
    /// none before it).
    pub fn new(installed: bool) -> Updates {
        Updates {
            installed: RefCell::new(installed.then(|| VERSION.to_string())),
            ..Updates::default()
        }
    }

    /// The app has an updater: Check for Updates… can check.
    pub fn available(&self) -> bool {
        self.updater.borrow().is_some()
    }
}

/// Starts the updater, if the app has one, with the windows the app opened
/// with. On a version just installed, those windows say so.
pub fn start(state: &Rc<State>, mt: MainThread) {
    if state.updates.installed.borrow().is_some() {
        *state.updates.sweeps.borrow_mut() =
            state.windows.all().iter().map(|window| window.id).collect();
    }
    let settings = state.db.settings().unwrap_or_default();
    let weak = Rc::downgrade(state);
    // `platform/updater.rs` defers every `changed` callback through `mt.later`,
    // so `updater` is always stored on `state.updates` before any runs.
    let updater = Updater::start(
        mt,
        options(&settings),
        Box::new(move |updater_state| {
            changed(&weak, mt, updater_state);
        }),
    );
    let Some(updater) = updater else {
        return;
    };
    let updater = Rc::new(updater);
    let initial = updater.state();
    *state.updates.updater.borrow_mut() = Some(updater);
    // Apply and broadcast initial state (such as a pending Ready update on
    // Windows).
    update(state, mt, &initial);
    commands::update_main_menu(state, mt);
}

pub fn info(state: &State) -> UpdateInfo {
    info_for(updater_state(state))
}

pub fn shown(state: &State) -> Shown {
    shown_for(
        updater_state(state),
        state.updates.shown.get(),
        state.updates.installed.borrow().clone(),
    )
}

/// Whether window `id` opened with the app on a version just installed, and
/// has not been told yet.
pub fn take_sweep(state: &State, id: WindowId) -> bool {
    state.updates.sweeps.borrow_mut().remove(&id)
}

/// Download Update in Settings or on the sidebar card.
pub fn download(state: &State) {
    state.updates.asked.set(None);
    state.updates.shown.set(true);
    if let Some(updater) = updater(state) {
        updater.download();
    }
    ipc::broadcast_update(state);
}

/// The card's close button: done with the version just installed.
pub fn dismiss(state: &State) {
    state.updates.installed.borrow_mut().take();
    ipc::broadcast_update(state);
}

/// Choosing Beta checks at once, so the first beta needn't wait for the next
/// scheduled check.
pub fn settings_changed(state: &State, settings: &Settings, joining_beta: bool) {
    if let Some(updater) = updater(state) {
        updater.set_options(options(settings));
        if joining_beta {
            updater.check(false);
        }
    }
}

/// Check for Updates…, chosen in `window`: an update shows in its card; with
/// none, a toast says so once the check is over.
pub fn check(state: &State, window: WindowId) {
    let Some(updater) = updater(state) else {
        return;
    };
    match updater.state() {
        UpdaterState::Available { .. }
        | UpdaterState::Downloading { .. }
        | UpdaterState::Ready { .. } => {
            state.updates.asked.set(None);
            state.updates.shown.set(true);
            ipc::broadcast_update(state);
            if let Some(window) = state.windows.get(window) {
                ipc::send_open_update(&window);
            }
        }
        _ => {
            state.updates.asked.set(Some(window));
            updater.check(true);
            // If the updater did not enter `Checking` (for example, it was
            // already in a terminal state and suppressed a duplicate
            // transition, or finished synchronously), settle `asked` now so a
            // stale request cannot fire hours later on a background check.
            let after = updater.state();
            if !matches!(outcome_for_asked(&after), AskedOutcome::Wait) {
                answer(state, &after);
            }
        }
    }
}

/// A manual check. Settings shows the result in place. The main menu also
/// asks for a card or toast in the window it came from (`check`).
pub fn check_now(state: &State) {
    state.updates.asked.set(None);
    if let Some(updater) = updater(state) {
        updater.check(true);
    }
}

/// Chromium's Settings asks as it opens, About being one of its pages: a
/// check, unless an update waits.
pub fn about_asked(state: &State) {
    if let Some(updater) = updater(state) {
        updater.check(false);
    }
}

/// The quit can no longer be cancelled. With an update ready, the updater
/// installs it once the app has quit, and on a relaunch, launches the app
/// again.
pub fn quit_committed(state: &State, mt: MainThread) {
    let Some(updater) = updater(state) else {
        return;
    };
    let ready = matches!(updater.state(), UpdaterState::Ready { .. });
    let install = quit_install(ready, mt.is_relaunching(), || {
        mt.leave_relaunch_to_app().is_ok()
    });
    if let Some(relaunch) = install {
        updater.install_as_app_quits(relaunch);
    }
}

fn updater(state: &State) -> Option<Rc<Updater>> {
    state.updates.updater.borrow().clone()
}

fn updater_state(state: &State) -> Option<UpdaterState> {
    updater(state).map(|updater| updater.state())
}

fn info_for(status: Option<UpdaterState>) -> UpdateInfo {
    UpdateInfo {
        current: VERSION,
        status,
    }
}

// The updater's new state. A download shows once the card has offered the
// update, whatever starts it: the card, Automatic Updates turned on, or
// About.
fn update(state: &State, mt: MainThread, now: &UpdaterState) {
    match now {
        UpdaterState::Downloading { .. } | UpdaterState::Ready { .. } => {}
        UpdaterState::Available { .. } => state.updates.shown.set(true),
        _ => state.updates.shown.set(false),
    }
    let downloading = matches!(now, UpdaterState::Downloading { .. });
    let was_downloading = state.updates.downloading.replace(downloading);
    if matches!(now, UpdaterState::Failed { .. }) {
        let stage = match was_downloading {
            true => UpdateStage::Download,
            false => UpdateStage::Check,
        };
        analytics::record(state, Event::UpdateFailed { stage });
    }
    set_about(mt, now);
    answer(state, now);
    ipc::broadcast_update(state);
}

enum AskedOutcome {
    Wait,
    Clear,
    Toast(OwnToast),
    OpenCard,
}

fn outcome_for_asked(now: &UpdaterState) -> AskedOutcome {
    match now {
        UpdaterState::Checking => AskedOutcome::Wait,
        UpdaterState::Idle => AskedOutcome::Clear,
        UpdaterState::UpToDate => AskedOutcome::Toast(OwnToast::UpToDate),
        UpdaterState::Failed { .. } => AskedOutcome::Toast(OwnToast::UpdateCheckFailed),
        UpdaterState::Available { .. }
        | UpdaterState::Downloading { .. }
        | UpdaterState::Ready { .. } => AskedOutcome::OpenCard,
    }
}

// Check for Updates…'s answer, once the check is over.
fn answer(state: &State, now: &UpdaterState) {
    let Some(id) = state.updates.asked.get() else {
        return;
    };
    let outcome = outcome_for_asked(now);
    if matches!(outcome, AskedOutcome::Wait) {
        return;
    }
    state.updates.asked.take();
    if matches!(outcome, AskedOutcome::Clear) {
        return;
    }
    let Some(window) = state
        .windows
        .get(id)
        .or_else(|| state.windows.last_used(Kind::Tabbed))
    else {
        return;
    };
    match outcome {
        AskedOutcome::Toast(toast) => {
            if let Some(browser) = window.browser() {
                let _ = toasts::show(&browser, toast);
            }
        }
        AskedOutcome::OpenCard => {
            state.updates.shown.set(true);
            ipc::send_open_update(&window);
        }
        AskedOutcome::Wait | AskedOutcome::Clear => unreachable!(),
    }
}

fn shown_for(
    state: Option<UpdaterState>,
    shown_download: bool,
    installed: Option<String>,
) -> Shown {
    let state = state.unwrap_or(UpdaterState::Idle);
    let (phase, version, progress) = match state {
        UpdaterState::Available { version } => (Phase::Available, Some(version), None),
        UpdaterState::Downloading { version, progress } if shown_download => {
            (Phase::Downloading, Some(version), progress)
        }
        UpdaterState::Ready { version } => (Phase::Ready, Some(version), None),
        _ => (Phase::None, None, None),
    };
    Shown {
        phase,
        version,
        progress,
        installed,
    }
}

// What the updater does with an update as the app quits: nothing (None), or
// install it, and launch the app again (true) or not. The relaunch is taken
// from Chromium (`take_relaunch`) only with an update ready. If it can't be,
// Chromium launches this version again, and the update waits.
fn quit_install(
    ready: bool,
    relaunching: bool,
    take_relaunch: impl FnOnce() -> bool,
) -> Option<bool> {
    if !ready {
        return None;
    }
    if !relaunching {
        return Some(false);
    }
    take_relaunch().then_some(true)
}

fn options(settings: &Settings) -> UpdaterOptions {
    UpdaterOptions {
        automatic: settings.automatic_updates,
        beta: settings.beta_updates,
    }
}

// The updater's `changed`.
fn changed(state: &Weak<State>, mt: MainThread, now: &UpdaterState) {
    if let Some(state) = state.upgrade() {
        update(&state, mt, now);
    }
}

// Tells Chromium's About page. It has no line for an update found and not
// downloaded, which the card offers: About shows none until it downloads,
// and asks for no check meanwhile.
fn set_about(mt: MainThread, now: &UpdaterState) {
    let about = about_state_for(now);
    if let Err(error) = mt.set_update_state(&about) {
        eprintln!("Wren could not tell About of its update: {error:?}");
    }
}

fn about_state_for(now: &UpdaterState) -> UpdateState {
    match now {
        UpdaterState::Idle | UpdaterState::Checking => UpdateState::new(UpdateStatus::Checking),
        UpdaterState::Available { .. } => UpdateState::new(UpdateStatus::None),
        UpdaterState::Downloading { progress, .. } => UpdateState {
            progress: progress.map_or(-1, |progress| (progress * 100.0).round() as i32),
            ..UpdateState::new(UpdateStatus::Downloading)
        },
        UpdaterState::Ready { version } => UpdateState {
            version: Some(version.clone()),
            ..UpdateState::new(UpdateStatus::Ready)
        },
        UpdaterState::UpToDate => UpdateState::new(UpdateStatus::UpToDate),
        UpdaterState::Failed { message } => UpdateState {
            message: Some(message.clone()),
            ..UpdateState::new(UpdateStatus::Failed)
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn settings_distinguishes_a_missing_updater_from_an_idle_one() {
        assert_eq!(
            serde_json::to_value(info_for(None)).unwrap(),
            json!({ "current": VERSION, "status": null })
        );
        assert_eq!(
            serde_json::to_value(info_for(Some(UpdaterState::Idle))).unwrap(),
            json!({ "current": VERSION, "status": { "phase": "idle" } })
        );
    }

    #[test]
    fn settings_gets_progress_but_no_platform_error_text() {
        let downloading = UpdaterState::Downloading {
            version: "1.2.3".into(),
            progress: Some(0.5),
        };
        assert_eq!(
            serde_json::to_value(downloading).unwrap(),
            json!({ "phase": "downloading", "version": "1.2.3", "progress": 0.5 })
        );
        let failed = UpdaterState::Failed {
            message: "An internal error".into(),
        };
        assert_eq!(
            serde_json::to_value(failed).unwrap(),
            json!({ "phase": "failed" })
        );
    }

    #[test]
    fn shown_for_hides_background_download_and_preserves_installed_version() {
        let dl = UpdaterState::Downloading {
            version: "2.0.0".into(),
            progress: Some(0.25),
        };
        let hidden = shown_for(Some(dl.clone()), false, Some("1.0.0".into()));
        assert_eq!(hidden.phase, Phase::None);
        assert_eq!(hidden.version, None);
        assert_eq!(hidden.progress, None);
        assert_eq!(hidden.installed.as_deref(), Some("1.0.0"));

        let visible = shown_for(Some(dl), true, None);
        assert_eq!(
            serde_json::to_value(&visible).unwrap(),
            json!({
                "phase": "downloading",
                "version": "2.0.0",
                "progress": 0.25,
                "installed": null
            })
        );

        let ready = shown_for(
            Some(UpdaterState::Ready {
                version: "2.0.0".into(),
            }),
            false,
            None,
        );
        assert_eq!(ready.phase, Phase::Ready);
        assert_eq!(ready.version.as_deref(), Some("2.0.0"));
    }

    #[test]
    fn about_state_for_maps_all_updater_states() {
        assert_eq!(
            about_state_for(&UpdaterState::Idle).status,
            UpdateStatus::Checking
        );
        assert_eq!(
            about_state_for(&UpdaterState::Available {
                version: "1.1.0".into()
            })
            .status,
            UpdateStatus::None
        );
        let indeterminate = about_state_for(&UpdaterState::Downloading {
            version: "1.1.0".into(),
            progress: None,
        });
        assert_eq!(indeterminate.status, UpdateStatus::Downloading);
        assert_eq!(indeterminate.progress, -1);

        let partial = about_state_for(&UpdaterState::Downloading {
            version: "1.1.0".into(),
            progress: Some(0.456),
        });
        assert_eq!(partial.progress, 46);

        let ready = about_state_for(&UpdaterState::Ready {
            version: "1.1.0".into(),
        });
        assert_eq!(ready.status, UpdateStatus::Ready);
        assert_eq!(ready.version.as_deref(), Some("1.1.0"));

        let failed = about_state_for(&UpdaterState::Failed {
            message: "network".into(),
        });
        assert_eq!(failed.status, UpdateStatus::Failed);
        assert_eq!(failed.message.as_deref(), Some("network"));
    }

    #[test]
    fn quit_installs_a_ready_update_and_takes_the_relaunch_only_for_it() {
        let taken = Cell::new(0);
        let take = |ok: bool| {
            let taken = &taken;
            move || {
                taken.set(taken.get() + 1);
                ok
            }
        };
        assert_eq!(quit_install(false, true, take(true)), None);
        assert_eq!(quit_install(false, false, take(true)), None);
        assert_eq!(quit_install(true, false, take(true)), Some(false));
        assert_eq!(taken.get(), 0);
        assert_eq!(quit_install(true, true, take(true)), Some(true));
        assert_eq!(quit_install(true, true, take(false)), None);
        assert_eq!(taken.get(), 2);
    }

    #[test]
    fn new_updates_tracks_installed_version_and_sweeps_fire_once() {
        let fresh = Updates::new(true);
        assert_eq!(fresh.installed.borrow().as_deref(), Some(VERSION));
        assert!(!fresh.available());

        let unchanged = Updates::new(false);
        assert_eq!(unchanged.installed.borrow().as_deref(), None);

        fresh.sweeps.borrow_mut().insert(WindowId(7));
        assert!(fresh.sweeps.borrow_mut().remove(&WindowId(7)));
        assert!(!fresh.sweeps.borrow_mut().remove(&WindowId(7)));
    }

    #[test]
    fn outcome_for_asked_waits_only_while_checking_and_clears_idle() {
        assert!(matches!(
            outcome_for_asked(&UpdaterState::Checking),
            AskedOutcome::Wait
        ));
        assert!(matches!(
            outcome_for_asked(&UpdaterState::Idle),
            AskedOutcome::Clear
        ));
        assert!(matches!(
            outcome_for_asked(&UpdaterState::UpToDate),
            AskedOutcome::Toast(OwnToast::UpToDate)
        ));
        assert!(matches!(
            outcome_for_asked(&UpdaterState::Failed {
                message: "offline".into()
            }),
            AskedOutcome::Toast(OwnToast::UpdateCheckFailed)
        ));
        assert!(matches!(
            outcome_for_asked(&UpdaterState::Available {
                version: "2.0.0".into()
            }),
            AskedOutcome::OpenCard
        ));
        assert!(matches!(
            outcome_for_asked(&UpdaterState::Downloading {
                version: "2.0.0".into(),
                progress: Some(0.5)
            }),
            AskedOutcome::OpenCard
        ));
        assert!(matches!(
            outcome_for_asked(&UpdaterState::Ready {
                version: "2.0.0".into()
            }),
            AskedOutcome::OpenCard
        ));
    }
}
