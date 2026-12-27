// The app's end of the `wren://` tab-page IPC relay carried by Wren Components
// (`extensions/wren-components/bridge/`). A page in a tab has no `wren`
// WebView bridge, so Wren Components opens a native port per page, handshakes
// with Chromium's verified origin and incognito flag, and relays RPC calls and
// events. `ipc/contract.rs` registers calls (`handle_call`) and sends events
// (`send`); `src/renderer/ipc/relay.ts` and `tab-link.ts` are the page side.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use wren::{Error, NativePort, Profile};

use crate::app::State;
use crate::pages::{self, Page};

#[derive(Clone, Copy)]
struct PageSession {
    page: &'static str,
    incognito: bool,
}

type Handler = Rc<dyn Fn(Call)>;

/// Active relayed-page native ports and call handlers.
#[derive(Default)]
pub(crate) struct Bridge {
    sessions: RefCell<HashMap<NativePort, PageSession>>,
    // By page host and call name.
    handlers: RefCell<HashMap<(&'static str, String), Handler>>,
}

/// Where a relayed call comes from. A WebView call uses `Here::default()`.
#[derive(Default)]
pub struct Here {
    /// The Profile of the page's tab; an incognito tab's original one, so
    /// check `incognito` before mutating it.
    pub profile: Option<Profile>,
    /// Whether the page's tab is incognito.
    pub incognito: bool,
}

/// One relayed call from a tab page, to answer once. Dropping it unanswered
/// sends an error so the page's promise never hangs.
pub struct Call {
    port: NativePort,
    id: u64,
    args: Value,
    incognito: bool,
    answered: bool,
}

impl Call {
    /// Deserialises the page's arguments as `V`.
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

    /// Answers the page with a value or an error. If the encoded reply exceeds
    /// Chromium native messaging's 1 MiB limit or fails to send, falls back to
    /// a small error reply so the page's promise rejects instead of hanging.
    pub fn answer<A: Serialize>(mut self, result: Result<A, String>) {
        self.answered = true;
        let message = match result
            .and_then(|value| serde_json::to_value(value).map_err(|error| error.to_string()))
        {
            Ok(value) => json!({ "id": self.id, "value": value }),
            Err(error) => json!({ "id": self.id, "error": error }),
        };
        if let Err(error) = send_to(self.port, &message) {
            eprintln!("Wren could not send a page answer: {error:?}");
            let fallback = json!({
                "id": self.id,
                "error": "Wren could not send the answer.",
            });
            let _ = send_to(self.port, &fallback);
        }
    }
}

impl Drop for Call {
    fn drop(&mut self) {
        if !self.answered {
            let message = json!({ "id": self.id, "error": "Wren did not answer." });
            let _ = send_to(self.port, &message);
        }
    }
}

/// Registers `handler` for relayed `page`'s call `name`. Only `ipc/contract.rs`
/// calls this (`scripts/check/boundaries.ts`).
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

/// Broadcasts `event` with `value` to every open relayed tab of `page`. Only
/// `ipc/contract.rs` calls this (`scripts/check/boundaries.ts`).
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
        .filter(|(_, session)| session.page == page.host)
        .map(|(port, _)| *port)
        .collect();
    for port in ports {
        if let Err(error) = send_to(port, &message) {
            eprintln!("Wren could not send a page event: {error:?}");
        }
    }
}

/// Accepts a native port whose handshake opens a relayed `wren://` page.
pub(super) fn accept_port(state: &State, port: NativePort, message: &Value) -> bool {
    let Some(session) = parse_open(message) else {
        return false;
    };
    state
        .extensions
        .bridge
        .sessions
        .borrow_mut()
        .insert(port, session);
    true
}

/// Handles a call message on an open relayed-page port. Returns `false` if
/// the message is malformed and the port should be closed.
pub(super) fn receive(state: &State, port: NativePort, message: Value) -> bool {
    let Some(session) = state
        .extensions
        .bridge
        .sessions
        .borrow()
        .get(&port)
        .copied()
    else {
        return false;
    };
    let (Some(id), Some(name)) = (
        message.get("id").and_then(Value::as_u64),
        message.get("call").and_then(Value::as_str),
    ) else {
        return false;
    };
    let handler = state
        .extensions
        .bridge
        .handlers
        .borrow()
        .get(&(session.page, name.to_owned()))
        .cloned();
    let call = Call {
        port,
        id,
        args: message.get("args").cloned().unwrap_or(Value::Null),
        incognito: session.incognito,
        answered: false,
    };
    match handler {
        Some(handler) => handler(call),
        None => call.answer::<()>(Err(format!("The page has no call “{name}”."))),
    }
    true
}

/// Forgets a closed relayed-page port.
pub(super) fn close_port(state: &State, port: NativePort) {
    state.extensions.bridge.sessions.borrow_mut().remove(&port);
}

fn parse_open(message: &Value) -> Option<PageSession> {
    let open = message.get("open")?;
    let origin = open.get("origin")?.as_str()?;
    let page = pages::relayed_by_origin(origin)?;
    Some(PageSession {
        page: page.host,
        incognito: open.get("incognito")?.as_bool()?,
    })
}

fn send_to(port: NativePort, message: &Value) -> Result<(), Error> {
    port.send(&message.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_open_accepts_only_relayed_wren_pages() {
        let ok = parse_open(&json!({ "open": { "origin": "wren://migrate", "incognito": false } }));
        assert!(matches!(
            ok,
            Some(PageSession {
                page: "migrate",
                incognito: false
            })
        ));
        assert!(
            parse_open(&json!({ "open": { "origin": "wren://ui", "incognito": false } })).is_none()
        );
        assert!(
            parse_open(&json!({ "open": { "origin": "https://example.com", "incognito": false } }))
                .is_none()
        );
        assert!(parse_open(&json!({ "watched": 42 })).is_none());
    }
}
