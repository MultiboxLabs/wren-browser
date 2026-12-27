// Archiving: a tab left unused for as long as the user's setting says
// (db/settings.rs) is closed. What a window shows is never archived, nor is
// a pin's tab: only a Browser's listed tabs in the background, which the app
// looks over every minute, and as the setting changes.

use std::rc::{Rc, Weak};
use std::time::{Duration, SystemTime};

use wren::{Browser, BrowserTab, MainThread, TabAlerts, TabState};

use super::roles;
use crate::app::State;
use crate::features::analytics::Event;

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
        state.analytics.record(Event::TabsArchived { count });
    }
}

// The Browser's tabs to archive.
fn due(state: &State, browser: &Browser, now: SystemTime, after: Duration) -> Vec<BrowserTab> {
    let shown = shown(browser);
    super::all(browser)
        .into_iter()
        .filter(|&tab| should_archive(state, tab, &shown, now, after))
        .collect()
}

// What the Browser's window shows as its space comes to the front: its
// active tab, and the other of the active tab's split. Chromium keeps the
// active tab's last use current itself, but not the other of its split's.
fn shown(browser: &Browser) -> Vec<BrowserTab> {
    let Some(active) = browser.active_tab() else {
        return Vec::new();
    };
    match super::split_of(active).and_then(|split| split.state().ok()) {
        Some(split) => [split.first, split.second].into_iter().flatten().collect(),
        None => vec![active],
    }
}

// Whether `tab` has gone unused for `after`, and nothing keeps it: it is a
// tab of the list, so no pin's and not a placeholder, and is not `shown` or
// in use.
fn should_archive(
    app: &State,
    tab: BrowserTab,
    shown: &[BrowserTab],
    now: SystemTime,
    after: Duration,
) -> bool {
    let is_shown = shown.contains(&tab);
    let listed = roles::is_listed(app, tab);
    if is_shown || !listed {
        return false;
    }
    let Ok(state) = tab.state() else {
        return false;
    };
    is_due(
        is_shown,
        listed,
        in_use(&state),
        super::last_active_in(&state),
        now,
        after,
    )
}

fn is_due(
    shown: bool,
    listed: bool,
    in_use: bool,
    last_active: SystemTime,
    now: SystemTime,
    after: Duration,
) -> bool {
    !shown
        && listed
        && !in_use
        && now
            .duration_since(last_active)
            .is_ok_and(|unused| unused >= after)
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
    fn is_due_requires_listed_hidden_idle_tab_past_threshold() {
        let now = UNIX_EPOCH + Duration::from_secs(10_000);
        let after = Duration::from_secs(3_600);
        let old = now - after;
        let fresh = now - Duration::from_secs(3_599);
        let future = now + Duration::from_secs(10);

        assert!(is_due(false, true, false, old, now, after));
        assert!(!is_due(false, true, false, fresh, now, after));
        assert!(!is_due(false, true, false, future, now, after));
        assert!(!is_due(true, true, false, old, now, after));
        assert!(!is_due(false, false, false, old, now, after));
        assert!(!is_due(false, true, true, old, now, after));
    }
}
