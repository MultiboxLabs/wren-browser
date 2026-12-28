// What the user is told when the database (db/open.rs) did not open as they
// left it. If its file did not open at all, a dialog asks what to do before
// any window opens, and startup waits for the answer: with the file unread, a
// window would look as if every space and pin were gone. Carrying on then is a
// temporary run, which keeps nothing, and its windows say so. If a backup took
// a damaged file's place, the windows say when it is from.

use std::cell::Cell;
use std::rc::Rc;

use serde::Serialize;
use ts_rs::TS;
use wren::MainThread;

use crate::app::{State, strings};
use crate::db::Cause;
use crate::features::analytics::{self, Event};
use crate::features::windows;
use crate::ipc;
use crate::platform;

/// Where the newest Wren is.
const LATEST: &str = "https://wrenbrowser.com";

#[derive(Default)]
pub struct Recovery {
    stage: Cell<Stage>,
    /// The temporary run is to open on `LATEST`.
    shows_latest: Cell<bool>,
    /// The user has read that a backup was restored.
    dismissed: Cell<bool>,
}

#[derive(Clone, Copy, Default, PartialEq)]
enum Stage {
    #[default]
    NotAsked,
    /// The dialog is up, or the app quits or relaunches as it was answered.
    Asking,
    Temporary,
}

/// What a window's page says of the database.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(rename = "RecoveryNotice")]
pub enum Notice {
    /// Nothing in this run is kept.
    Temporary,
    /// A backup taken then, in milliseconds since 1970, took a damaged file's
    /// place.
    Restored { taken: f64 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Choice {
    TryAgain,
    Continue,
    StartFresh,
    GetLatest,
    Quit,
}

impl Choice {
    fn label(self) -> &'static str {
        match self {
            Choice::TryAgain => strings::recovery::buttons::TRY_AGAIN,
            Choice::Continue => strings::recovery::buttons::CONTINUE_TEMPORARILY,
            Choice::StartFresh => strings::recovery::buttons::START_FRESH,
            Choice::GetLatest => strings::recovery::buttons::GET_LATEST,
            Choice::Quit => platform::QUIT_BUTTON,
        }
    }
}

// What the dialog offers, the default first and Escape's last. A file that is
// not damaged may still open, so it offers no way to do without it for good.
fn choices(cause: Cause) -> &'static [Choice] {
    match cause {
        Cause::Corrupt => &[
            Choice::TryAgain,
            Choice::Continue,
            Choice::StartFresh,
            Choice::Quit,
        ],
        Cause::Newer => &[Choice::GetLatest, Choice::Continue, Choice::Quit],
        Cause::Busy | Cause::DiskFull | Cause::NoAccess | Cause::Failed => {
            &[Choice::TryAgain, Choice::Continue, Choice::Quit]
        }
    }
}

fn reason(cause: Cause) -> &'static str {
    match cause {
        Cause::Busy => strings::recovery::dialog::BUSY,
        Cause::Corrupt => strings::recovery::dialog::CORRUPT,
        Cause::DiskFull => strings::recovery::dialog::DISK_FULL,
        Cause::NoAccess => strings::recovery::dialog::NO_ACCESS,
        Cause::Newer => strings::recovery::dialog::NEWER,
        Cause::Failed => strings::recovery::dialog::FAILED,
    }
}

/// Whether startup is to stop here, as the database's file did not open and
/// the user is asked what to do: `State::start` runs again if they carry on. A
/// performance run, with no one to answer, never asks.
pub fn holds_start(state: &Rc<State>, mt: MainThread) -> bool {
    let Some(cause) = state.db.failure().filter(|_| state.perf.is_none()) else {
        return false;
    };
    match state.recovery.stage.get() {
        Stage::Temporary => return false,
        Stage::Asking => {}
        Stage::NotAsked => {
            state.recovery.stage.set(Stage::Asking);
            // The dialog runs a loop of its own, so not in Wren Runtime's call.
            let state = state.clone();
            mt.later(move |mt| ask(&state, mt, cause));
        }
    }
    true
}

/// Whether the user is still being asked, so no window may open.
pub fn is_asking(state: &State) -> bool {
    state.recovery.stage.get() == Stage::Asking
}

fn ask(state: &Rc<State>, mt: MainThread, mut cause: Cause) {
    loop {
        let choices = choices(cause);
        let labels: Vec<&str> = choices.iter().map(|choice| choice.label()).collect();
        let body = format!(
            "{}\n\n{}",
            reason(cause),
            strings::recovery::dialog::TEMPORARY
        );
        let chosen = platform::ask(strings::recovery::dialog::TITLE, &body, &labels)
            .and_then(|index| choices.get(index).copied());
        // With no dialog to ask in, the browser still runs, and says that it
        // keeps nothing.
        match chosen.unwrap_or(Choice::Continue) {
            // The next run opens the file: this one has read from memory.
            Choice::TryAgain => match state.db.try_file() {
                Ok(()) => return mt.relaunch(),
                Err(now) => cause = now,
            },
            Choice::StartFresh => match state.db.set_file_aside() {
                Ok(()) => return mt.relaunch(),
                Err(error) => eprintln!("Wren could not set its database aside: {error}"),
            },
            Choice::GetLatest => {
                state.recovery.shows_latest.set(true);
                return go_on(state, mt);
            }
            Choice::Continue => return go_on(state, mt),
            Choice::Quit => return mt.quit(),
        }
    }
}

fn go_on(state: &Rc<State>, mt: MainThread) {
    state.recovery.stage.set(Stage::Temporary);
    state.start(mt);
}

/// Startup is done: shows where the newest Wren is, if the user asked, and
/// counts a backup that was restored.
pub fn started(state: &Rc<State>, mt: MainThread) {
    if state.recovery.shows_latest.take() {
        windows::show_page(state, mt, LATEST);
    }
    if state.db.restored().is_some() {
        analytics::record(state, Event::DatabaseRestored);
    }
}

/// What a window's page says of the database, if anything.
pub fn notice(state: &State) -> Option<Notice> {
    if state.recovery.stage.get() == Stage::Temporary {
        return Some(Notice::Temporary);
    }
    let taken = state.db.restored()?;
    (!state.recovery.dismissed.get()).then_some(Notice::Restored {
        taken: taken as f64 * 1000.0,
    })
}

/// The user has read that a backup was restored: no window says so any more.
/// What a temporary run says stays.
pub fn dismiss(state: &State) {
    state.recovery.dismissed.set(true);
    ipc::broadcast_recovery_notice(state);
}

#[cfg(test)]
mod tests {
    use super::*;

    const CAUSES: [Cause; 6] = [
        Cause::Busy,
        Cause::Corrupt,
        Cause::DiskFull,
        Cause::NoAccess,
        Cause::Newer,
        Cause::Failed,
    ];

    #[test]
    fn every_cause_can_carry_on_or_quit_and_escape_quits() {
        for cause in CAUSES {
            let choices = choices(cause);
            assert!(choices.contains(&Choice::Continue));
            assert_eq!(choices.last(), Some(&Choice::Quit));
        }
    }

    #[test]
    fn only_a_damaged_file_can_be_done_without() {
        for cause in CAUSES {
            let offers = choices(cause).contains(&Choice::StartFresh);
            assert_eq!(offers, cause == Cause::Corrupt);
        }
    }
}
