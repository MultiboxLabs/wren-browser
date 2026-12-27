// The app's end of the relay Wren Components makes between one of Wren's
// own pages in a tab (wren://migrate) and the app: a page in a tab has no
// `wren` to call the app with, as a web view of the app's has. Each page
// open gets a native port of its own (extensions/wren-components/bridge/),
// whose first message says which page it is, from Chromium; then the page's
// calls, each answered, as `wren.invoke`'s are, and the app's messages to
// it, as `wren.on` gets them. src/renderer/ipc/tab-link.ts is the page's
// side, and ipc/contract.rs registers each page's calls (`handle_call`).
//
// Any other site's page with a video being watched has a port too
// (extensions/wren-components/auto-pip/). Its first message says which tab it
// is in, by the ID extensions know the tab by, and each after how the page is,
// which is tabs/auto_pip.rs's to act on. The port keeps that ID and looks the
// tab up as it is needed: a popup's page moved to a tab is a new tab to the
// app, while its port stays open.
// The app says on it whether the page's window is in use.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use wren::{BrowserTab, MainThread, NativePort, NativePortEvent, Profile};

use crate::app::State;
use crate::features::tabs::auto_pip;
use crate::pages::{self, Page, SCHEME};

/// The pages Wren Components relays, which bridge/worker.js lists too.
const RELAYED: [&Page; 1] = [&pages::MIGRATE];

/// A port: from when it opens to its first message, then what that made it.
#[derive(Clone, Copy, PartialEq)]
enum Session {
    Waiting,
    Open {
        page: &'static str,
        incognito: bool,
    },
    /// A page of the tab extensions know by this ID has a video being watched
    /// in it.
    Watched {
        extension_tab: i32,
    },
}

type Handler = Rc<dyn Fn(Call)>;

/// The active native-port sessions and page call handlers for Wren Components.
#[derive(Default)]
pub(crate) struct Bridge {
    sessions: RefCell<HashMap<NativePort, Session>>,
    // By page (its host) and call.
    handlers: RefCell<HashMap<(&'static str, String), Handler>>,
}

/// Where a call comes from. A page that is in no tab is in no profile either.
#[derive(Default)]
pub struct Here {
    /// The Profile of the page's tab; an incognito tab's original one, so
    /// check `incognito` before changing it.
    pub profile: Option<Profile>,
    /// Whether the page's tab is incognito.
    pub incognito: bool,
}

/// One call of a page's, to answer once, then or later. One that is never
/// answered fails as it is dropped.
pub struct Call {
    port: NativePort,
    id: u64,
    args: Value,
    incognito: bool,
    answered: bool,
}

impl Call {
    /// What the page passed, as `V`. It comes from a page: refuse what does
    /// not fit.
    pub fn args<V: DeserializeOwned>(&self) -> Result<V, String> {
        V::deserialize(&self.args).map_err(|error| error.to_string())
    }

    /// Where the page is.
    pub fn here(&self) -> Here {
        Here {
            profile: self.port.profile(),
            incognito: self.incognito,
        }
    }

    /// Answers the page: the value, or why it could not be had.
    pub fn answer<A: Serialize>(mut self, result: Result<A, String>) {
        self.answered = true;
        let message = match result
            .and_then(|value| serde_json::to_value(value).map_err(|error| error.to_string()))
        {
            Ok(value) => json!({ "id": self.id, "value": value }),
            Err(error) => json!({ "id": self.id, "error": error }),
        };
        send_to(self.port, &message);
    }
}

impl Drop for Call {
    fn drop(&mut self) {
        if !self.answered {
            let message = json!({ "id": self.id, "error": "Wren did not answer." });
            send_to(self.port, &message);
        }
    }
}

/// Answers `page`'s call `name` with `handler`, which answers the `Call`
/// itself, then or later.
pub fn handle_call(
    state: &State,
    page: &'static Page,
    name: &str,
    handler: impl Fn(Call) + 'static,
) {
    state
        .extensions
        .bridge
        .handlers
        .borrow_mut()
        .insert((page.host, name.to_owned()), Rc::new(handler));
}

/// Sends every open `page` the message `event`, with `value`, as `wren.on`
/// gets one.
pub fn send<V: Serialize + ?Sized>(state: &State, page: &Page, event: &str, value: &V) {
    let Ok(value) = serde_json::to_value(value) else {
        return;
    };
    let message = json!({ "event": event, "value": value });
    let ports: Vec<NativePort> = state
        .extensions
        .bridge
        .sessions
        .borrow()
        .iter()
        .filter(|(_, session)| {
            matches!(session, Session::Open { page: host, .. } if *host == page.host)
        })
        .map(|(port, _)| *port)
        .collect();
    for port in ports {
        send_to(port, &message);
    }
}

fn send_to(port: NativePort, message: &Value) {
    // A message over 1 MiB is refused: a page is sent IDs (icons::id), never
    // what they name.
    if let Err(error) = port.send(&message.to_string()) {
        eprintln!("Wren could not send a page a message: {error:?}");
    }
}

/// Each event of each of Wren Components' ports (components.rs).
pub fn serve(state: &State, mt: MainThread, port: NativePort, event: NativePortEvent) {
    match event {
        NativePortEvent::Opened => {
            state
                .extensions
                .bridge
                .sessions
                .borrow_mut()
                .insert(port, Session::Waiting);
        }
        NativePortEvent::Message(json) => receive(state, mt, port, &json),
        NativePortEvent::Closed => {
            let mut sessions = state.extensions.bridge.sessions.borrow_mut();
            let closed = sessions.remove(&port);
            // Each of a tab's frames with a video has a port of its own.
            let is_last = !sessions.values().any(|session| Some(*session) == closed);
            drop(sessions);
            if let Some(Session::Watched { extension_tab }) = closed
                && is_last
                && let Some(tab) = BrowserTab::from_extension_tab_id(mt, extension_tab)
            {
                auto_pip::seen(state, tab);
            }
        }
    }
}

fn receive(state: &State, mt: MainThread, port: NativePort, json: &str) {
    let Ok(message) = serde_json::from_str::<Value>(json) else {
        return refuse(state, port);
    };
    let session = state
        .extensions
        .bridge
        .sessions
        .borrow()
        .get(&port)
        .copied();
    match session {
        // Its first message: which page it is, or which tab's.
        Some(Session::Waiting) => match opened(&message).or_else(|| watched(mt, &message)) {
            Some(session) => {
                state
                    .extensions
                    .bridge
                    .sessions
                    .borrow_mut()
                    .insert(port, session);
                if let Session::Watched { extension_tab } = session
                    && let Some(tab) = BrowserTab::from_extension_tab_id(mt, extension_tab)
                {
                    auto_pip::opened(state, tab);
                }
            }
            None => refuse(state, port),
        },
        Some(Session::Open { page, incognito }) => call(state, port, page, incognito, message),
        Some(Session::Watched { extension_tab }) => match serde_json::from_value(message) {
            Ok(report) => {
                // None as the tab closes, before its port does.
                if let Some(tab) = BrowserTab::from_extension_tab_id(mt, extension_tab) {
                    auto_pip::reported(state, tab, report);
                }
            }
            Err(_) => refuse(state, port),
        },
        None => refuse(state, port),
    }
}

// The session a port's first message opens: one of `RELAYED`, by the origin
// Chromium gave the service worker.
fn opened(message: &Value) -> Option<Session> {
    let open = message.get("open")?;
    let origin = open.get("origin")?.as_str()?;
    let page = RELAYED
        .iter()
        .find(|page| origin == format!("{SCHEME}://{}", page.host))?;
    Some(Session::Open {
        page: page.host,
        incognito: open.get("incognito")?.as_bool()?,
    })
}

// The session of a page with a video being watched, by the ID Chromium told the
// service worker its tab has. None for one that is no tab open now.
fn watched(mt: MainThread, message: &Value) -> Option<Session> {
    let extension_tab = i32::try_from(message.get("watched")?.as_i64()?).ok()?;
    BrowserTab::from_extension_tab_id(mt, extension_tab)?;
    Some(Session::Watched { extension_tab })
}

/// The tabs with a page that has a video being watched.
pub fn watched_tabs(state: &State, mt: MainThread) -> HashSet<BrowserTab> {
    let sessions = state.extensions.bridge.sessions.borrow();
    sessions
        .values()
        .filter_map(|session| match session {
            Session::Watched { extension_tab } => {
                BrowserTab::from_extension_tab_id(mt, *extension_tab)
            }
            _ => None,
        })
        .collect()
}

/// Tells the pages of `tab` with a video being watched whether its window is
/// in use. Each answers with how it is.
pub fn tell_window_in_use(state: &State, tab: BrowserTab, in_use: bool) {
    let Some(extension_tab) = tab.extension_tab_id() else {
        return;
    };
    let message = json!({ "windowInUse": in_use });
    let ports: Vec<NativePort> = state
        .extensions
        .bridge
        .sessions
        .borrow()
        .iter()
        .filter(|(_, session)| **session == Session::Watched { extension_tab })
        .map(|(port, _)| *port)
        .collect();
    for port in ports {
        send_to(port, &message);
    }
}

fn call(state: &State, port: NativePort, page: &'static str, incognito: bool, message: Value) {
    let (Some(id), Some(name)) = (
        message.get("id").and_then(Value::as_u64),
        message.get("call").and_then(Value::as_str),
    ) else {
        return refuse(state, port);
    };
    let handler = state
        .extensions
        .bridge
        .handlers
        .borrow()
        .get(&(page, name.to_owned()))
        .cloned();
    let call = Call {
        port,
        id,
        args: message.get("args").cloned().unwrap_or(Value::Null),
        incognito,
        answered: false,
    };
    match handler {
        Some(handler) => handler(call),
        None => call.answer::<()>(Err(format!("The page has no call “{name}”."))),
    }
}

// A port that says what it should not: it is closed, and `Closed` follows.
fn refuse(state: &State, port: NativePort) {
    state.extensions.bridge.sessions.borrow_mut().remove(&port);
    let _ = port.close();
}
