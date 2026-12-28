// The usage report: what is counted in one day of use of one run, sent as the
// event `usage` (analytics/mod.rs) as Wren quits, or as another day of use
// starts. It is saved as it grows, and a clean quit forgets it, so one still
// there at launch is of a run that ended without quitting.
//
// A day is UTC's, as it is for PostHog.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value};

use crate::db::{UsageCounts, UsageReport};

const DAY: u64 = 24 * 60 * 60 * 1000;

/// An empty report of a run, `base` its version and platform.
pub fn new(base: &Map<String, Value>, now: SystemTime) -> UsageReport {
    UsageReport {
        base: base.clone(),
        opened: millis(now),
        last_active: None,
        active_minutes: 0,
        minutes_used: 0,
        counts: UsageCounts::new(),
        setup: Map::new(),
    }
}

/// Counts a minute that has passed, in which Wren was in front if `active`.
/// The first active minute of another day starts a report of its own, and
/// gives the one before to send.
pub fn minute_passed(
    report: &mut UsageReport,
    now: SystemTime,
    active: bool,
) -> Option<UsageReport> {
    let now_millis = millis(now);
    let ended = (active && now_millis / DAY != used_at(report) / DAY).then(|| {
        let next = new(&report.base, now);
        std::mem::replace(report, next)
    });
    report.minutes_used += 1;
    if active {
        report.active_minutes += 1;
        report.last_active = Some(now_millis);
    }
    ended.filter(|ended| !is_empty(ended))
}

/// Whether there is nothing in it to send.
pub fn is_empty(report: &UsageReport) -> bool {
    report.counts.is_empty() && report.minutes_used == 0
}

/// When it was last in use, which is the time of its event.
pub fn time(report: &UsageReport) -> SystemTime {
    UNIX_EPOCH + Duration::from_millis(used_at(report))
}

/// What its event carries, over the base properties.
pub fn properties(report: UsageReport) -> Map<String, Value> {
    let mut properties = report.setup;
    properties.extend(
        report
            .counts
            .into_iter()
            .map(|(name, count)| (name, count.into())),
    );
    properties.insert("active_minutes".into(), report.active_minutes.into());
    properties.insert("minutes_used".into(), report.minutes_used.into());
    properties
}

fn used_at(report: &UsageReport) -> u64 {
    report.last_active.unwrap_or(report.opened)
}

fn millis(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(day: u64, minute: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_millis(day * DAY + minute * 60_000)
    }

    #[test]
    fn a_day_of_use_ends_as_the_next_one_starts() {
        let mut report = new(&Map::new(), at(10, 0));
        assert!(minute_passed(&mut report, at(10, 1), true).is_none());
        report.counts.insert("space_created".into(), 1);
        // Left open overnight, it is still the first day's.
        assert!(minute_passed(&mut report, at(11, 1), false).is_none());
        assert_eq!((report.active_minutes, report.minutes_used), (1, 2));

        let ended = minute_passed(&mut report, at(12, 5), true).unwrap();
        assert_eq!(time(&ended), at(10, 1));
        assert_eq!(ended.counts["space_created"], 1);
        assert_eq!((report.active_minutes, report.minutes_used), (1, 1));
        assert!(report.counts.is_empty());
        assert_eq!(time(&report), at(12, 5));
    }

    #[test]
    fn an_empty_report_is_not_sent() {
        let mut report = new(&Map::new(), at(10, 0));
        assert!(is_empty(&report));
        assert!(minute_passed(&mut report, at(11, 0), true).is_none());
        assert!(!is_empty(&report));
    }

    #[test]
    fn carries_the_counts_and_the_setup_beside_the_minutes() {
        let mut report = new(&Map::new(), at(10, 0));
        report.counts.insert("tabs_archived".into(), 4);
        report.setup.insert("spaces".into(), "2-5".into());
        report.minutes_used = 30;
        report.active_minutes = 12;
        assert_eq!(
            Value::Object(properties(report)),
            serde_json::json!({
                "spaces": "2-5",
                "tabs_archived": 4,
                "minutes_used": 30,
                "active_minutes": 12,
            })
        );
    }
}
