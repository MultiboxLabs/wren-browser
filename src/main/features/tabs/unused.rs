// Which tabs have gone unused, for what Wren does to them by itself: closing
// them (archive.rs) and unloading them (unload.rs). Both go by one rule,
// and are looked over together every minute.

use std::rc::{Rc, Weak};
use std::time::{Duration, SystemTime};

use wren::{Browser, BrowserTab, MainThread, TabAlerts, TabState};

use super::{archive, unload};
use crate::app::State;

const EVERY: Duration = Duration::from_secs(60);

/// Archives and unloads what is due now, and then every minute while the
/// app runs.
pub fn start(mt: MainThread, state: &Rc<State>) {
    look_over(mt, Rc::downgrade(state));
}

fn look_over(mt: MainThread, state: Weak<State>) {
    let Some(strong) = state.upgrade() else {
        return;
    };
    // First, so a tab due for both only closes.
    archive::archive_due(&strong);
    unload::unload_due(&strong);
    mt.after(EVERY, move |mt| look_over(mt, state));
}

/// The rows of each of the windows' Browsers that have gone unused for
/// `after`, of the tabs `takes` says yes to: a tab, or a split's two. A Mini
/// Wren has no tabs of the user's to look over.
pub(super) fn rows(
    state: &State,
    after: Duration,
    takes: impl Fn(BrowserTab) -> bool,
) -> Vec<(Browser, Vec<Vec<BrowserTab>>)> {
    let now = SystemTime::now();
    let mut every = Vec::new();
    for window in state.windows.all() {
        if window.is_mini_wren() {
            continue;
        }
        for browser in window.browsers() {
            let rows = rows_in(state, &browser, now, after, &takes);
            if !rows.is_empty() {
                every.push((browser, rows));
            }
        }
    }
    every
}

// A tab, its split partner, and any peeks in front of them are due only when
// all of them are hidden, idle past `after`, and not in use.
fn rows_in(
    state: &State,
    browser: &Browser,
    now: SystemTime,
    after: Duration,
    takes: impl Fn(BrowserTab) -> bool,
) -> Vec<Vec<BrowserTab>> {
    let shown = super::shown(state, browser);
    let mut seen = Vec::new();
    let mut due = Vec::new();
    for tab in super::all(browser) {
        if seen.contains(&tab) || !takes(tab) {
            continue;
        }
        let row = super::with_split(tab);
        seen.extend(row.iter().copied());
        let row_all_taken = row.iter().all(|each| takes(*each));
        let covered = super::with_peeks(state, &row);
        let members: Option<Vec<_>> = covered
            .iter()
            .map(|each| {
                let tab_state = each.state().ok()?;
                Some((
                    shown.contains(each),
                    in_use(&tab_state),
                    super::last_active_in(&tab_state),
                ))
            })
            .collect();
        if let Some(members) = members
            && row_is_due(row_all_taken, &members, now, after)
        {
            due.push(row);
        }
    }
    due
}

fn is_tab_idle(
    shown: bool,
    in_use: bool,
    last_active: SystemTime,
    now: SystemTime,
    after: Duration,
) -> bool {
    !shown
        && !in_use
        && now
            .duration_since(last_active)
            .is_ok_and(|unused| unused >= after)
}

fn row_is_due(
    row_all_taken: bool,
    members: &[(bool, bool, SystemTime)],
    now: SystemTime,
    after: Duration,
) -> bool {
    row_all_taken
        && !members.is_empty()
        && members.iter().all(|&(shown, in_use, last_active)| {
            is_tab_idle(shown, in_use, last_active, now, after)
        })
}

// Whether the tab is in use without being shown, as Chrome's tab alerts say:
// playing sound (unless muted), using the camera or microphone, sharing the
// screen or being captured, in picture-in-picture, or connected to a USB,
// HID, serial or Bluetooth device. Or its page would ask before it closes
// (beforeunload): what the user wrote there would be lost.
fn in_use(state: &TabState) -> bool {
    is_in_use(state.alerts, state.muted, state.may_ask_before_close)
}

fn is_in_use(alerts: TabAlerts, muted: bool, may_ask_before_close: bool) -> bool {
    let mut bits = alerts.bits();
    if muted {
        bits &= !TabAlerts::AUDIBLE.bits();
    }
    bits != 0 || may_ask_before_close
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::UNIX_EPOCH;

    #[test]
    fn in_use_ignores_muted_audio_but_keeps_other_alerts_and_beforeunload() {
        assert!(!is_in_use(TabAlerts::empty(), false, false));
        assert!(is_in_use(TabAlerts::AUDIBLE, false, false));
        // Muted audio does not keep a tab in use.
        assert!(!is_in_use(TabAlerts::AUDIBLE, true, false));
        // Other alerts stay active even when muted.
        assert!(is_in_use(
            TabAlerts::AUDIBLE | TabAlerts::CAMERA,
            true,
            false
        ));
        assert!(is_in_use(TabAlerts::MICROPHONE, false, false));
        assert!(is_in_use(TabAlerts::CAPTURING_SCREEN, false, false));
        assert!(is_in_use(TabAlerts::empty(), false, true));
    }

    #[test]
    fn row_is_due_requires_every_member_and_peek_to_be_hidden_idle_and_unused() {
        let now = UNIX_EPOCH + Duration::from_secs(10_000);
        let after = Duration::from_secs(3_600);
        let old = now - after;
        let fresh = now - Duration::from_secs(3_599);
        let future = now + Duration::from_secs(10);

        // Single listed tab.
        assert!(row_is_due(true, &[(false, false, old)], now, after));
        assert!(!row_is_due(true, &[(false, false, fresh)], now, after));
        assert!(!row_is_due(true, &[(false, false, future)], now, after));
        assert!(!row_is_due(true, &[(true, false, old)], now, after));
        assert!(!row_is_due(true, &[(false, true, old)], now, after));
        assert!(!row_is_due(false, &[(false, false, old)], now, after));
        assert!(!row_is_due(true, &[], now, after));

        // Split row (two halves) or row with a peek: due only if all are.
        assert!(row_is_due(
            true,
            &[(false, false, old), (false, false, old)],
            now,
            after
        ));
        assert!(!row_is_due(
            true,
            &[(false, false, old), (false, false, fresh)],
            now,
            after
        ));
        assert!(!row_is_due(
            true,
            &[(false, false, old), (false, true, old)],
            now,
            after
        ));
        assert!(!row_is_due(
            true,
            &[(false, false, old), (true, false, old)],
            now,
            after
        ));
        // Split with a peek covering one half: active peek blocks the whole row.
        assert!(!row_is_due(
            true,
            &[
                (false, false, old),
                (false, false, old),
                (false, false, fresh)
            ],
            now,
            after
        ));
        assert!(row_is_due(
            true,
            &[
                (false, false, old),
                (false, false, old),
                (false, false, old)
            ],
            now,
            after
        ));
    }
}
