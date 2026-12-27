// Archiving: a tab left unused for as long as the user's setting says
// (db/settings.rs) is closed. What a window shows is never archived, nor is
// a pin's tab: only a Browser's listed tabs in the background, which the app
// looks over every minute, and as the setting changes.

use std::rc::{Rc, Weak};
use std::time::{Duration, SystemTime};

use wren::{Browser, BrowserTab, MainThread, TabAlerts, TabState};

use super::roles;
use crate::app::State;
use crate::features::analytics::{self, Event};

const EVERY: Duration = Duration::from_secs(60);

/// Archives what is due now, and then every minute while the app runs.
pub fn start(mt: MainThread, state: &Rc<State>) {
    look_over(mt, Rc::downgrade(state));
}

fn look_over(mt: MainThread, state: Weak<State>) {
    let Some(strong) = state.upgrade() else {
        return;
    };
    archive_due(&strong);
    mt.after(EVERY, move |mt| look_over(mt, state));
}

/// Closes each tab of the windows' Browsers that has gone unused for longer
/// than the setting says. A Mini Wren has no tabs of the user's to
/// archive.
pub fn archive_due(state: &State) {
    let after = match state.db.settings() {
        Ok(settings) => settings.archive_after.duration(),
        Err(error) => return eprintln!("Wren archived no tabs: {error}"),
    };
    let now = SystemTime::now();
    let mut count = 0;
    for window in state.windows.all() {
        if window.is_mini_wren() {
            continue;
        }
        for browser in window.browsers() {
            let due = due(state, &browser, now, after);
            if due.is_empty() {
                continue;
            }
            match super::closes::try_close(
                state,
                &browser,
                &due,
                super::closes::CloseOptions::best_effort(),
            ) {
                Ok(()) => count += due.len(),
                Err(error) => eprintln!("Wren archived no tabs: {error:?}"),
            }
        }
    }
    if count > 0 {
        analytics::record(state, Event::TabsArchived { count });
    }
}

// The Browser's tabs to archive, decided per row: a listed tab, its split
// partner, and any peeks in front of them are archived only when all of them
// are hidden, idle past `after`, and not in use.
fn due(state: &State, browser: &Browser, now: SystemTime, after: Duration) -> Vec<BrowserTab> {
    let shown = super::shown(state, browser);
    let mut seen = Vec::new();
    let mut result = Vec::new();
    for tab in super::listed(state, browser) {
        if seen.contains(&tab) {
            continue;
        }
        let row = super::with_split(tab);
        seen.extend(row.iter().copied());
        let row_all_listed = row.iter().all(|each| roles::is_listed(state, *each));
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
            && row_is_due(row_all_listed, &members, now, after)
        {
            result.extend(row);
        }
    }
    result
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
    row_all_listed: bool,
    members: &[(bool, bool, SystemTime)],
    now: SystemTime,
    after: Duration,
) -> bool {
    row_all_listed
        && !members.is_empty()
        && members.iter().all(|&(shown, in_use, last_active)| {
            is_tab_idle(shown, in_use, last_active, now, after)
        })
}

// Whether the tab is in use without being shown, as Chrome's tab alerts say:
// playing sound (unless muted), using the camera or microphone, sharing the
// screen or being captured, in picture-in-picture, or connected to a USB,
// HID, serial or Bluetooth device. Or its page would ask before it closes
// (beforeunload): archiving it would lose what the user wrote there.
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
        // Muted audio does not block archiving.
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

        // Split row (two halves) or row with a peek: archived only if all are due.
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
