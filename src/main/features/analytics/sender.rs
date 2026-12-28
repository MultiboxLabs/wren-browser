// The thread that posts events to PostHog: at once, then every half minute
// for what did not get through. The caller keeps each event on disk
// (db/analytics.rs) until it is among `take_done`, so one queued here when
// the app crashes is sent by the next run.

use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

const RETRY: Duration = Duration::from_secs(30);
/// How long a quit waits for what is left to be sent.
const FLUSH_WAIT: Duration = Duration::from_secs(2);

enum Message {
    Events(Vec<Value>),
    /// Drops what is queued.
    Clear,
    /// Sends now, then answers.
    Flush(mpsc::Sender<()>),
}

/// What became of a post.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Posted {
    Accepted,
    /// PostHog will never take it, so trying again is no use.
    Refused,
    /// It may get through later.
    Failed,
}

pub struct Sender {
    messages: mpsc::Sender<Message>,
    done: Done,
}

/// The UUIDs of the events not to send again.
type Done = Arc<Mutex<Vec<String>>>;

impl Sender {
    /// Starts the thread, which posts to `url` with `key`.
    pub fn start(url: String, key: &'static str) -> Sender {
        let (messages, received) = mpsc::channel();
        let done = Done::default();
        let finished = done.clone();
        let spawned = thread::Builder::new()
            .name("analytics".into())
            .spawn(move || run(received, &finished, &url, key));
        if let Err(error) = spawned {
            eprintln!("Wren could not start sending analytics: {error}");
        }
        Sender { messages, done }
    }

    /// Posts `events`, each with a `uuid`, in one batch with what is queued.
    pub fn send(&self, events: Vec<Value>) {
        let _ = self.messages.send(Message::Events(events));
    }

    pub fn clear(&self) {
        let _ = self.messages.send(Message::Clear);
    }

    /// Sends what is queued, waiting `FLUSH_WAIT` at most.
    pub fn flush(&self) {
        let (done, sent) = mpsc::channel();
        if self.messages.send(Message::Flush(done)).is_ok() {
            let _ = sent.recv_timeout(FLUSH_WAIT);
        }
    }

    /// The UUIDs of the events PostHog accepted or refused since last asked.
    pub fn take_done(&self) -> Vec<String> {
        std::mem::take(&mut self.done.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

fn run(messages: mpsc::Receiver<Message>, done: &Done, url: &str, key: &str) {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .build()
        .into();
    let post = |batch: &[Value]| {
        let body = json!({ "api_key": key, "batch": batch }).to_string();
        let answer = agent
            .post(url)
            .header("Content-Type", "application/json")
            .send(&body);
        match answer {
            Ok(_) => Posted::Accepted,
            Err(ureq::Error::StatusCode(status)) => refused_or_failed(status),
            Err(_) => Posted::Failed,
        }
    };
    let mut queue = Vec::new();
    // When to try again; none while nothing is queued, so the thread sleeps.
    let mut retry: Option<Instant> = None;
    loop {
        let message = match retry {
            Some(at) => messages.recv_timeout(at.saturating_duration_since(Instant::now())),
            None => messages.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        let flushed = match message {
            Ok(Message::Events(events)) => {
                queue.extend(events);
                None
            }
            Ok(Message::Clear) => {
                queue.clear();
                None
            }
            Ok(Message::Flush(flushed)) => Some(flushed),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        send(&mut queue, done, post);
        retry = (!queue.is_empty()).then(|| Instant::now() + RETRY);
        if let Some(flushed) = flushed {
            let _ = flushed.send(());
        }
    }
}

// A 4xx is the batch's own fault, but for a timeout or too many requests.
fn refused_or_failed(status: u16) -> Posted {
    match status {
        408 | 429 => Posted::Failed,
        400..=499 => Posted::Refused,
        _ => Posted::Failed,
    }
}

// Posts what is queued, and keeps it only if it may get through later.
fn send(queue: &mut Vec<Value>, done: &Done, post: impl Fn(&[Value]) -> Posted) {
    if queue.is_empty() || post(queue) == Posted::Failed {
        return;
    }
    let uuids = queue
        .drain(..)
        .filter_map(|event| event["uuid"].as_str().map(str::to_owned));
    done.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .extend(uuids);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_what_failed_until_it_is_accepted_or_refused() {
        for end in [Posted::Accepted, Posted::Refused] {
            let done = Done::default();
            let mut queue = vec![json!({ "uuid": "a" }), json!({ "uuid": "b" })];
            send(&mut queue, &done, |_| Posted::Failed);
            assert_eq!(queue.len(), 2);
            assert!(done.lock().unwrap().is_empty());
            send(&mut queue, &done, |_| end);
            assert!(queue.is_empty());
            assert_eq!(*done.lock().unwrap(), ["a", "b"]);
        }
    }

    #[test]
    fn gives_up_only_on_what_posthog_will_never_take() {
        assert_eq!(refused_or_failed(400), Posted::Refused);
        assert_eq!(refused_or_failed(413), Posted::Refused);
        assert_eq!(refused_or_failed(408), Posted::Failed);
        assert_eq!(refused_or_failed(429), Posted::Failed);
        assert_eq!(refused_or_failed(503), Posted::Failed);
    }
}
