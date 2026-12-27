// Usage data, sent to PostHog: whether people keep using Wren, how it holds
// up, and which of its own features they use.
// Only what `Event` names is counted, never what is browsed: no address,
// title, text typed or name of the user's. Stable and Beta send; Dev builds
// and performance runs do not, nor any while the user has turned it off
// (Help Improve Wren).
//
// PostHog's free tier takes a million events a month, so the app sends one
// event a launch: `app_opened`, as the first window shows. Every other event
// adds to a count, saved through `State.db` (db/analytics.rs), and the counts
// since the last `app_opened` go with the next one. Each install is a person
// in PostHog, with the app's version and platform as its properties.
//
// The event goes to a thread of its own (sender.rs), started lazily only when
// sharing is on and an event is sent, so sending never waits on the network
// and opting out spawns no background thread.

mod crashes;
mod crashpad;
mod event;
mod sender;
mod time;

use std::cell::{Cell, RefCell};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value, json};

pub use crashes::{catch_panics, watch_page_crashes};
pub use event::{
    Crash, CrashKind, Event, LibrarySection, OmniboxPick, OpensIn, PinKind, PinTo, Setting,
    SpaceField, SplitFrom, TabFrom,
};

use crate::app::State;
use crate::app::channel::Channel;
use crate::db::{Db, UsageCounts};
use crate::features::updates::VERSION;
use crate::platform;
use sender::Sender;

/// The PostHog project's key. It only lets one send events to the project,
/// and PostHog means it to be public.
const KEY: &str = "phc_tLdkFcdMf9uFWxCWG7a5MurdyGB5BmVJxQ8nSPnK6TAS";
/// The project's region: the EU.
const HOST: &str = "https://eu.i.posthog.com";
/// Dev builds send too, for trying events out. Never commit it `true`.
const SEND_DEV: bool = false;

pub struct Analytics {
    /// None where this build never sends.
    sending: Option<Sending>,
    /// The user shares usage data (`Settings::share_usage_data`).
    on: Cell<bool>,
    /// When the app started, which `app_opened`'s `launch_ms` and the
    /// minutes used count from.
    started: Instant,
    /// `app_opened` was sent, or would have been.
    opened: Cell<bool>,
    /// The version of the last run, if it was another, for `app_opened`.
    updated_from: RefCell<Option<String>>,
}

struct Sending {
    /// Started lazily on first send so opting out spawns no background thread.
    sender: RefCell<Option<Sender>>,
    /// The install's, the `distinct_id` of `app_opened`.
    id: String,
    /// The app's version and platform, which `app_opened` carries and sets
    /// on the install's person.
    base: Map<String, Value>,
    /// What was counted since `app_opened` was last sent.
    counts: RefCell<UsageCounts>,
}

impl Sending {
    // The install's ID, its base properties, and the counts saved in `db`.
    fn start(db: &Db, channel: Channel) -> Sending {
        let id = db.analytics_id(new_id).unwrap_or_else(|error| {
            eprintln!("Wren could not keep its analytics ID: {error}");
            new_id()
        });
        let base = json!({
            "app_version": VERSION,
            "channel": channel.name(),
            "os": platform::OS_NAME,
            "os_version": platform::os_version(),
            "arch": std::env::consts::ARCH,
        });
        let Value::Object(base) = base else {
            unreachable!()
        };
        let counts = db.usage_counts().unwrap_or_else(|error| {
            eprintln!("Wren could not read its usage counts: {error}");
            UsageCounts::new()
        });
        Sending {
            sender: RefCell::new(None),
            id,
            base,
            counts: RefCell::new(counts),
        }
    }

    fn save(&self, db: &Db) {
        if let Err(error) = db.save_usage_counts(&self.counts.borrow()) {
            eprintln!("Wren could not save its usage counts: {error}");
        }
    }

    fn send(&self, event: Value) {
        let mut slot = self.sender.borrow_mut();
        let sender = slot.get_or_insert_with(|| Sender::start(format!("{HOST}/batch/"), KEY));
        sender.send(event);
    }

    fn clear_queue(&self) {
        if let Some(sender) = self.sender.borrow().as_ref() {
            sender.clear();
        }
    }

    fn flush(&self) {
        if let Some(sender) = self.sender.borrow().as_ref() {
            sender.flush();
        }
    }
}

/// Whether a build of `channel` sends, in a performance run or not.
pub(super) fn sends(channel: Channel, perf: bool) -> bool {
    !perf && (SEND_DEV || !matches!(channel, Channel::Dev))
}

impl Analytics {
    /// Starts counting, where this build sends, and counts the crashes since
    /// the last run. `on`: the user shares usage data.
    /// `data`: the app's data folder, Crashpad's among it. `updated_from`: the
    /// version of the last run, if it was another.
    pub fn start(
        db: &Db,
        data: &Path,
        channel: Channel,
        perf: bool,
        on: bool,
        updated_from: Option<String>,
    ) -> Analytics {
        let started = Instant::now();
        let sending = sends(channel, perf).then(|| Sending::start(db, channel));
        let analytics = Analytics {
            sending,
            on: Cell::new(on),
            started,
            opened: Cell::new(false),
            updated_from: RefCell::new(updated_from),
        };
        match db.take_crash() {
            Ok(Some(location)) => analytics.record_in(
                db,
                Event::AppCrashed {
                    kind: CrashKind::Panic,
                    location: Some(location),
                },
            ),
            Ok(None) => {}
            Err(error) => eprintln!("Wren could not read its last crash: {error}"),
        }
        analytics.record_native_crashes(db, data);
        analytics
    }

    // Those Crashpad caught since the last counted. The mark moves on even
    // while nothing is sent, so turning sharing on sends none from before.
    fn record_native_crashes(&self, db: &Db, data: &Path) {
        let last = match db.last_crash_report() {
            Ok(last) => last,
            Err(error) => return eprintln!("Wren could not read its crash reports: {error}"),
        };
        let (new, mark) = crashpad::new_since(&crashpad::reports(data), last);
        for _ in new {
            self.record_in(
                db,
                Event::AppCrashed {
                    kind: CrashKind::Native,
                    location: None,
                },
            );
        }
        if let Some(mark) = mark.filter(|mark| Some(*mark) != last)
            && let Err(error) = db.set_last_crash_report(mark)
        {
            eprintln!("Wren could not note its crash reports: {error}");
        }
    }

    // Where this build sends and the user shares usage data.
    fn sending(&self) -> Option<&Sending> {
        self.sending.as_ref().filter(|_| self.on.get())
    }

    fn record_in(&self, db: &Db, event: Event) {
        let Some(sending) = self.sending() else {
            return;
        };
        let (name, amount) = event.tally();
        if amount == 0 {
            return;
        }
        *sending.counts.borrow_mut().entry(name).or_default() += amount;
        sending.save(db);
    }
}

/// Adds `event` to its count, saved through `State.db` for the next
/// `app_opened`.
pub fn record(state: &State, event: Event) {
    state.analytics.record_in(&state.db, event);
}

/// The user turned sharing usage data on or off. Turning it off drops what is
/// counted and queued without sending.
pub fn set_on(state: &State, on: bool) {
    if state.analytics.on.replace(on)
        && !on
        && let Some(sending) = &state.analytics.sending
    {
        sending.clear_queue();
        sending.counts.borrow_mut().clear();
        sending.save(&state.db);
    }
}

/// A window was shown: the first sends `app_opened`, with how long the app
/// took to open, the version it was updated from, and the saved counts.
pub fn window_shown(state: &State) {
    if state.analytics.opened.replace(true) {
        return;
    }
    let Some(sending) = state.analytics.sending() else {
        return;
    };
    let launch_ms = state.analytics.started.elapsed().as_millis() as u64;
    let counts = sending.counts.take();
    sending.save(&state.db);
    let mut properties = Map::new();
    for (name, count) in counts {
        properties.insert(name, count.into());
    }
    properties.extend(sending.base.clone());
    properties.insert("launch_ms".into(), launch_ms.into());
    if let Some(from) = state.analytics.updated_from.take() {
        properties.insert("updated_from".into(), from.into());
    }
    properties.insert("$set".into(), Value::Object(sending.base.clone()));
    properties.insert("$lib".into(), "wren".into());
    sending.send(json!({
        "event": "app_opened",
        "distinct_id": sending.id,
        "timestamp": time::rfc3339(SystemTime::now()),
        "properties": properties,
    }));
}

/// The app quits: counts the minutes it ran and flushes any queued events,
/// waiting briefly at most.
pub fn quit(state: &State) {
    let minutes = (state.analytics.started.elapsed().as_secs() + 30) / 60;
    record(state, Event::MinutesUsed { minutes });
    if let Some(sending) = state.analytics.sending() {
        sending.flush();
    }
}

// 128 random bits as hex; falls back to time + process hash rather than all
// zeros if the OS RNG fails so installs never collide on one PostHog person.
fn new_id() -> String {
    let mut bytes = [0u8; 16];
    if let Err(error) = getrandom::fill(&mut bytes) {
        eprintln!("Wren could not make an analytics ID: {error}");
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let mut h1 = DefaultHasher::new();
        (nanos, std::process::id(), 1u8).hash(&mut h1);
        let mut h2 = DefaultHasher::new();
        (nanos, std::process::id(), 2u8).hash(&mut h2);
        bytes[..8].copy_from_slice(&h1.finish().to_ne_bytes());
        bytes[8..].copy_from_slice(&h2.finish().to_ne_bytes());
    }
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_stable_and_beta_send() {
        assert!(sends(Channel::Stable, false));
        assert!(sends(Channel::Beta, false));
        assert_eq!(sends(Channel::Dev, false), SEND_DEV);
        assert!(!sends(Channel::Stable, true));
    }

    #[test]
    fn makes_a_new_id_each_time() {
        assert_eq!(new_id().len(), 32);
        assert_ne!(new_id(), new_id());
    }
}
