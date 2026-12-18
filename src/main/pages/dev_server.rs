// Answers wren:// requests from Vite's dev server, so a development build
// shows the same pages, at the same addresses, with Vite's live updates.
//
// A page load asks for hundreds of modules at once. A few threads fetch them
// over one pool of connections: a connection for each at once has the server
// reset some, and a page missing one of its modules never starts.

use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;

use wren::{SchemeFailure, SchemeRequest, SchemeResponse};

use crate::app::main_thread::MainOnce;

/// How many requests go to the server at once.
const FETCHERS: usize = 6;

struct Fetch {
    request: MainOnce<SchemeRequest>,
    url: String,
    /// The pages' policy (policy.rs), for the response if it is a page.
    policy: String,
}

/// The pool of fetcher threads talking to Vite's dev server.
pub(super) struct DevServer {
    fetches: Sender<Fetch>,
}

impl DevServer {
    pub(super) fn start() -> Self {
        Self {
            fetches: start_fetchers(),
        }
    }

    /// Fetches `url` off the main thread, and answers `request` with it back on
    /// the main thread, with `policy` if it is a page.
    pub(super) fn proxy(&self, request: SchemeRequest, url: String, policy: String) {
        // The fetchers end only when `DevServer` is dropped.
        let _ = self.fetches.send(Fetch {
            request: MainOnce::new(request),
            url,
            policy,
        });
    }
}

fn start_fetchers() -> Sender<Fetch> {
    // A 404 from the server is its answer, not a failed load.
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build()
        .into();
    let (sender, receiver) = mpsc::channel();
    let receiver = Arc::new(Mutex::new(receiver));
    for _ in 0..FETCHERS {
        let (agent, receiver) = (agent.clone(), receiver.clone());
        thread::spawn(move || fetcher(&agent, &receiver));
    }
    sender
}

fn fetcher(agent: &ureq::Agent, fetches: &Mutex<Receiver<Fetch>>) {
    loop {
        // Held only while it waits for the next, not while it fetches.
        let next = fetches.lock().map(|fetches| fetches.recv());
        let Ok(Ok(Fetch {
            request,
            url,
            policy,
        })) = next
        else {
            return;
        };
        let mut response = fetch(agent, &url);
        super::policy::apply(&mut response, &policy);
        let _ = wren::post_to_main_thread(move |_| {
            if let Some(request) = request.take() {
                let _ = request.respond(response);
            }
        });
    }
}

fn fetch(agent: &ureq::Agent, url: &str) -> SchemeResponse {
    let mut response = match agent.get(url).call() {
        Ok(response) => response,
        Err(error) => {
            eprintln!("Wren could not fetch {url} from the dev server: {error}");
            return SchemeResponse::Failure(SchemeFailure::Failed);
        }
    };
    let headers = response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .map(|value| vec![("Content-Type".to_owned(), value.to_owned())])
        .unwrap_or_default();
    let status = response.status().as_u16();
    match response.body_mut().read_to_vec() {
        Ok(body) => SchemeResponse::Data {
            body,
            status,
            headers,
        },
        Err(error) => {
            eprintln!("Wren could not read {url} from the dev server: {error}");
            SchemeResponse::Failure(SchemeFailure::Failed)
        }
    }
}
