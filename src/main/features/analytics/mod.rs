// Usage data, sent to PostHog: whether people keep using Wren, how it holds
// up, and which of its own features they use.
// Only what `Event` names is counted, never what is browsed: no address,
// title, text typed or name of the user's. Stable and Beta send; Dev builds
// and performance runs do not, nor any while the user has turned it off
// (Help Improve Wren).
//
// PostHog's free tier takes a million events a month, so the app sends few:
// `app_opened` as the first window shows, `usage` for each day of use of a
// run (report.rs), and `app_crashed` for each crash of the last run. Every
// `Event` adds to a count of the usage report. Each install is a person in
// PostHog, with the app's version and platform as its properties.
//
// An event is saved as unsent before it goes to a thread of its own
// (sender.rs), and stays so until PostHog accepts it, so neither a crash nor
// being offline loses it. The thread starts lazily, only when sharing is on
// and there is an event, so opting out spawns none.

mod crashes;
mod crashpad;
mod event;
mod report;
mod sender;
mod setup;
mod time;

use std::cell::{Cell, RefCell};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::rc::{Rc, Weak};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value, json};
use wren::MainThread;

pub use crashes::{catch_panics, watch_page_crashes};
pub use event::{
    Crash, Event, ImportEnd, LibrarySection, MiniWrenOn, OmniboxPick, OpensIn, PinKind, PinTo,
    Setting, SpaceField, SplitFrom, ThingEnd, UiPage, UnloadedBy, UpdateStage,
};

use crate::app::channel::Channel;
use crate::app::{State, for_each_page_window};
use crate::db::{Db, PendingCrash, UsageReport};
use crate::features::onboarding;
use crate::features::updates::VERSION;
use crate::platform;
use event::CrashKind;
use sender::Sender;

/// The PostHog project's key. It only lets one send events to the project,
/// and PostHog means it to be public.
const KEY: &str = "phc_tLdkFcdMf9uFWxCWG7a5MurdyGB5BmVJxQ8nSPnK6TAS";
/// The project's region: the EU.
const HOST: &str = "https://eu.i.posthog.com";
/// Dev builds send too, for trying events out. Never commit it `true`.
const SEND_DEV: bool = false;
/// The most events kept while they can't be sent; the oldest go first.
const KEPT: usize = 100;
/// How often the time in use is counted, and the events PostHog has accepted
/// are let go.
const EVERY: Duration = Duration::from_secs(60);

pub struct Analytics {
    /// None where this build never sends.
    sending: Option<Sending>,
    /// The user shares usage data (`Settings::share_usage_data`).
    on: Cell<bool>,
    /// When the app started, which `app_opened`'s `launch_ms` counts from.
    started: Instant,
    /// `app_opened` was sent, or would have been.
    opened: Cell<bool>,
    /// The version of the last run, if it was another, for `app_opened`.
    updated_from: RefCell<Option<String>>,
}

struct Sending {
    /// Started lazily on first send so opting out spawns no background thread.
    sender: RefCell<Option<Sender>>,
    /// The install's, the `distinct_id` of every event.
    id: String,
    /// The app's version and platform, which every event carries, and
    /// `app_opened` and `usage` set on the install's person.
    base: Map<String, Value>,
    /// What is being counted; none while the user shares nothing, or once
    /// the app quits.
    report: RefCell<Option<UsageReport>>,
    /// The events PostHog has not accepted yet, as saved.
    unsent: RefCell<Vec<Value>>,
}

impl Sending {
    // The install's ID, its base properties, and the events saved
    // in `db` that the last run could not send.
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
            "arch": platform::machine_arch().unwrap_or(std::env::consts::ARCH),
            "build_arch": std::env::consts::ARCH,
        });
        let Value::Object(base) = base else {
            unreachable!()
        };
        let unsent = db.unsent_events().unwrap_or_else(|error| {
            eprintln!("Wren could not read its unsent events: {error}");
            Vec::new()
        });
        Sending {
            sender: RefCell::new(None),
            id,
            base,
            report: RefCell::default(),
            unsent: RefCell::new(unsent),
        }
    }

    // Starts counting, in a report that is saved at once: finding it at the
    // next launch is how a run is known not to have quit.
    fn open_report(&self, db: &Db) {
        *self.report.borrow_mut() = Some(report::new(&self.base, SystemTime::now()));
        self.save_report(db);
    }

    fn save_report(&self, db: &Db) {
        if let Some(report) = &*self.report.borrow()
            && let Err(error) = db.save_usage_report(report)
        {
            eprintln!("Wren could not save its usage report: {error}");
        }
    }

    // Stops counting, and gives what was counted.
    fn close_report(&self) -> Option<UsageReport> {
        self.report.take()
    }

    fn forget_report(&self, db: &Db) {
        if let Err(error) = db.forget_usage_report() {
            eprintln!("Wren could not forget its usage report: {error}");
        }
    }

    fn send_report(&self, db: &Db, report: UsageReport) {
        if report::is_empty(&report) {
            return;
        }
        let (base, time) = (report.base.clone(), report::time(&report));
        let mut properties = report::properties(report);
        properties.insert("$set".into(), Value::Object(base.clone()));
        self.send_as(db, event_json("usage", &self.id, &base, time, properties));
    }

    fn save_unsent(&self, db: &Db) {
        if let Err(error) = db.save_unsent_events(&self.unsent.borrow()) {
            eprintln!("Wren could not save its unsent events: {error}");
        }
    }

    // Saves the event `name` as unsent, then sends it. `properties` are its
    // own, and win over the base ones.
    fn send(&self, db: &Db, name: &str, properties: Map<String, Value>) {
        let now = SystemTime::now();
        self.send_as(db, event_json(name, &self.id, &self.base, now, properties));
    }

    fn send_as(&self, db: &Db, event: Value) {
        keep(&mut self.unsent.borrow_mut(), event.clone());
        self.save_unsent(db);
        self.post(vec![event]);
    }

    // Sends what the last run could not.
    fn resend(&self) {
        let events = self.unsent.borrow().clone();
        if !events.is_empty() {
            self.post(events);
        }
    }

    fn post(&self, events: Vec<Value>) {
        let mut slot = self.sender.borrow_mut();
        let sender = slot.get_or_insert_with(|| Sender::start(format!("{HOST}/batch/"), KEY));
        sender.send(events);
    }

    // Lets go of the events that are not to be sent again.
    fn settle(&self, db: &Db) {
        let done = match self.sender.borrow().as_ref() {
            Some(sender) => sender.take_done(),
            None => return,
        };
        if done.is_empty() {
            return;
        }
        forget(&mut self.unsent.borrow_mut(), &done);
        self.save_unsent(db);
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

// An event as PostHog's batch takes it. Its UUID and time stay the same
// however often it is sent, by which PostHog tells a repeat.
fn event_json(
    name: &str,
    id: &str,
    base: &Map<String, Value>,
    time: SystemTime,
    own: Map<String, Value>,
) -> Value {
    let mut properties = base.clone();
    properties.insert("$lib".into(), "wren".into());
    properties.extend(own);
    json!({
        "event": name,
        "uuid": uuid(&new_id()),
        "distinct_id": id,
        "timestamp": time::rfc3339(time),
        "properties": properties,
    })
}

// Adds `event` to `unsent`, which keeps the last `KEPT`.
fn keep(unsent: &mut Vec<Value>, event: Value) {
    unsent.push(event);
    let over = unsent.len().saturating_sub(KEPT);
    unsent.drain(..over);
}

fn forget(unsent: &mut Vec<Value>, done: &[String]) {
    unsent.retain(|event| !done.iter().any(|uuid| event["uuid"] == uuid.as_str()));
}

/// Whether a build of `channel` sends, in a performance run or not.
pub(super) fn sends(channel: Channel, perf: bool) -> bool {
    !perf && (SEND_DEV || !matches!(channel, Channel::Dev))
}

impl Analytics {
    /// Starts counting, where this build sends, and sends the crashes since
    /// the last run and what that run could not send. A second launch, whose
    /// database is the first's, leaves all of it to the first. `on`: the user
    /// shares usage data. `data`: the app's data folder, Crashpad's among it.
    /// `updated_from`: the version of the last run, if it was another.
    pub fn start(
        db: &Db,
        data: &Path,
        channel: Channel,
        perf: bool,
        on: bool,
        updated_from: Option<String>,
    ) -> Analytics {
        let started = Instant::now();
        let sending = (db.is_ours() && sends(channel, perf)).then(|| Sending::start(db, channel));
        let analytics = Analytics {
            sending,
            on: Cell::new(on),
            started,
            opened: Cell::new(false),
            updated_from: RefCell::new(updated_from),
        };
        if !db.is_ours() {
            return analytics;
        }
        if let Err(error) = db.forget_old_counts() {
            eprintln!("Wren could not forget its old usage counts: {error}");
        }
        if let Some(sending) = analytics.sending() {
            sending.resend();
        }
        analytics.send_unfinished_run(db);
        match db.take_crash() {
            Ok(Some(crash)) => analytics.send_crash(db, panic_properties(crash)),
            Ok(None) => {}
            Err(error) => eprintln!("Wren could not read its last crash: {error}"),
        }
        analytics.send_native_crashes(db, data);
        if let Some(sending) = analytics.sending() {
            sending.open_report(db);
        }
        analytics
    }

    // A report still saved is of a run that did not quit.
    fn send_unfinished_run(&self, db: &Db) {
        let Some(sending) = self.sending() else {
            return;
        };
        match db.usage_report() {
            Ok(Some(report)) => {
                let mut properties = report.base.clone();
                properties.insert("kind".into(), json!(CrashKind::UncleanExit));
                sending.send(db, "app_crashed", properties);
                sending.send_report(db, report);
                sending.forget_report(db);
            }
            Ok(None) => {}
            Err(error) => eprintln!("Wren could not read its usage report: {error}"),
        }
    }

    fn send_crash(&self, db: &Db, properties: Map<String, Value>) {
        if let Some(sending) = self.sending() {
            sending.send(db, "app_crashed", properties);
        }
    }

    // Those Crashpad caught since the last counted. The mark moves on even
    // while nothing is sent, so turning sharing on sends none from before.
    fn send_native_crashes(&self, db: &Db, data: &Path) {
        let last = match db.last_crash_report() {
            Ok(last) => last,
            Err(error) => return eprintln!("Wren could not read its crash reports: {error}"),
        };
        let (new, mark) = crashpad::new_since(&crashpad::reports(data), last);
        // They are the last run's, which was of the version updated from, if any.
        let version = self.updated_from.borrow().clone();
        for _ in new {
            self.send_crash(db, crash_properties(CrashKind::Native, version.clone()));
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
        if let Some(report) = &mut *sending.report.borrow_mut() {
            *report.counts.entry(name).or_default() += amount;
        }
        sending.save_report(db);
    }
}

fn crash_properties(kind: CrashKind, version: Option<String>) -> Map<String, Value> {
    let mut properties = Map::new();
    properties.insert("kind".into(), json!(kind));
    if let Some(version) = version {
        properties.insert("app_version".into(), version.into());
    }
    properties
}

fn panic_properties(crash: PendingCrash) -> Map<String, Value> {
    let mut properties = crash_properties(CrashKind::Panic, crash.version);
    properties.insert("location".into(), crash.location.into());
    if let Some(channel) = crash.channel {
        properties.insert("channel".into(), channel.into());
    }
    properties
}

/// Counts the time in use from now on, each minute.
pub fn start(mt: MainThread, state: &Rc<State>) {
    let weak = Rc::downgrade(state);
    mt.after(EVERY, move |mt| minute_passed(mt, weak));
}

fn minute_passed(mt: MainThread, weak: Weak<State>) {
    let Some(state) = weak.upgrade() else {
        return;
    };
    if let Some(sending) = state.analytics.sending() {
        let mut active = false;
        for_each_page_window(&state, |_, page| active |= page.is_active());
        let ended = sending
            .report
            .borrow_mut()
            .as_mut()
            .and_then(|report| report::minute_passed(report, SystemTime::now(), active));
        if let Some(ended) = ended {
            sending.send_report(&state.db, ended);
        }
        // In the background nothing is written: the minutes go with the next
        // count, active minute or quit.
        if active {
            match setup::read(&state, mt) {
                Ok(setup) => {
                    if let Some(report) = &mut *sending.report.borrow_mut() {
                        report.setup = setup;
                    }
                }
                Err(error) => eprintln!("Wren could not read how it is set up: {error}"),
            }
            sending.save_report(&state.db);
        }
        sending.settle(&state.db);
    }
    mt.after(EVERY, move |mt| minute_passed(mt, weak));
}

/// Adds `event` to its count in the usage report, saved through `State.db`.
pub fn record(state: &State, event: Event) {
    state.analytics.record_in(&state.db, event);
}

/// The user turned sharing usage data on or off. Turning it off drops what is
/// counted and queued without sending.
pub fn set_on(state: &State, on: bool) {
    if state.analytics.on.replace(on) == on {
        return;
    }
    let Some(sending) = &state.analytics.sending else {
        return;
    };
    if on {
        return sending.open_report(&state.db);
    }
    sending.clear_queue();
    sending.close_report();
    sending.forget_report(&state.db);
    sending.unsent.borrow_mut().clear();
    sending.save_unsent(&state.db);
}

/// A window was shown: the first sends `app_opened`, with how long the app
/// took to open, whether that window is onboarding's, and the version it was
/// updated from.
pub fn window_shown(state: &State) {
    if state.analytics.opened.replace(true) {
        return;
    }
    let Some(sending) = state.analytics.sending() else {
        return;
    };
    let launch_ms = state.analytics.started.elapsed().as_millis() as u64;
    let mut properties = Map::new();
    let first_window = match onboarding::is_open(state) {
        true => "onboarding",
        false => "browser",
    };
    properties.insert("first_window".into(), first_window.into());
    properties.insert("launch_ms".into(), launch_ms.into());
    if let Some(from) = state.analytics.updated_from.take() {
        properties.insert("updated_from".into(), from.into());
    }
    properties.insert("$set".into(), Value::Object(sending.base.clone()));
    sending.send(&state.db, "app_opened", properties);
}

/// The app quits: sends the usage report and what is still queued, waiting
/// briefly at most.
pub fn quit(state: &State) {
    let Some(sending) = state.analytics.sending() else {
        return;
    };
    if let Some(report) = sending.close_report() {
        sending.send_report(&state.db, report);
    }
    sending.forget_report(&state.db);
    sending.flush();
    sending.settle(&state.db);
}

// `id`, 128 bits as hex, in the form of a random (version 4) UUID.
fn uuid(id: &str) -> String {
    format!(
        "{}-{}-4{}-8{}-{}",
        &id[..8],
        &id[8..12],
        &id[13..16],
        &id[17..20],
        &id[20..]
    )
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

    #[test]
    fn gives_an_event_a_uuid_and_lets_its_own_properties_win() {
        assert_eq!(
            uuid("0123456789abcdef0123456789abcdef"),
            "01234567-89ab-4def-8123-456789abcdef"
        );
        let Value::Object(base) = json!({ "app_version": "2.0.0", "os": "macos" }) else {
            unreachable!()
        };
        let crash = PendingCrash {
            location: "src/main/app.rs:10".into(),
            version: Some("1.0.0".into()),
            channel: None,
        };
        let event = event_json(
            "app_crashed",
            "id",
            &base,
            UNIX_EPOCH,
            panic_properties(crash),
        );
        assert_eq!(event["timestamp"], "1970-01-01T00:00:00.000Z");
        assert_eq!(event["uuid"].as_str().unwrap().len(), 36);
        assert_eq!(
            event["properties"],
            json!({
                "$lib": "wren",
                "kind": "panic",
                "location": "src/main/app.rs:10",
                "app_version": "1.0.0",
                "os": "macos",
            })
        );
    }

    #[test]
    fn keeps_events_until_they_are_done() {
        let mut unsent = Vec::new();
        for n in 0..KEPT + 2 {
            keep(&mut unsent, json!({ "uuid": n.to_string() }));
        }
        assert_eq!(unsent.len(), KEPT);
        assert_eq!(unsent[0]["uuid"], "2");
        forget(&mut unsent, &["2".into(), "4".into()]);
        assert_eq!(unsent.len(), KEPT - 2);
        assert_eq!(unsent[0]["uuid"], "3");
    }
}
