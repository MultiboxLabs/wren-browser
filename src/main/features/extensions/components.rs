// Wren Components: an internal extension (hidden from chrome://extensions)
// that runs scripts inside pages and talks to the app over one native host.
//
// This file owns shipping the extension and routing each incoming native port
// by its handshake message:
// - `{ "open": ... }` -> `extensions/bridge.rs` (relayed `wren://` tab pages)
// - `{ "watched": ... }` -> `tabs/auto_pip.rs` (pages with watched videos)

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use serde_json::Value;
use wren::{AppExtension, MainThread, NativeHost, NativePort, NativePortEvent, Startup};

use super::bridge;
use crate::app::State;
use crate::features::tabs::auto_pip;
use crate::platform;

/// Its ID, which its manifest's `key` gives
/// (`wren extension-id extensions/wren-components`).
const ID: &str = "mcijlkakinfeajlmhefinkikfdbkfpfe";

/// The native host it reaches the app at, which only it may reach; app-port.js
/// names it too.
const HOST: &str = "dev.multibox.wren.components";

#[derive(Clone, Copy, PartialEq, Eq)]
enum PortKind {
    Waiting,
    PageRelay,
    AutoPip,
}

/// Active native-port routing table for Wren Components.
#[derive(Default)]
pub(crate) struct Ports(RefCell<HashMap<NativePort, PortKind>>);

/// Lists it among the app's extensions, and declares its host. Its folder is
/// in the app's resources (`wren-app.json`).
pub fn ship(startup: &mut Startup) {
    let folder = platform::resources_dir().join("wren-components");
    startup
        .extensions
        .push(AppExtension::internal(folder.to_string_lossy()));
    startup
        .native_hosts
        .push(NativeHost::new(HOST, vec![ID.into()]));
}

/// Answers its host, once the app is ready.
pub fn ready(state: &Rc<State>, mt: MainThread) {
    let weak = Rc::downgrade(state);
    if let Err(error) = mt.set_native_host_handler(
        HOST,
        Some(Box::new(move |port, event| {
            if let Some(state) = weak.upgrade() {
                serve(&state, mt, port, event);
            }
        })),
    ) {
        eprintln!("Wren could not answer Wren Components: {error:?}");
    }
}

fn serve(state: &State, mt: MainThread, port: NativePort, event: NativePortEvent) {
    match event {
        NativePortEvent::Opened => {
            state
                .extensions
                .ports
                .0
                .borrow_mut()
                .insert(port, PortKind::Waiting);
        }
        NativePortEvent::Message(json) => {
            let Ok(message) = serde_json::from_str::<Value>(&json) else {
                return close_port(state, mt, port);
            };
            let kind = state.extensions.ports.0.borrow().get(&port).copied();
            match kind {
                Some(PortKind::Waiting) => {
                    if bridge::accept_port(state, port, &message) {
                        state
                            .extensions
                            .ports
                            .0
                            .borrow_mut()
                            .insert(port, PortKind::PageRelay);
                    } else if auto_pip::accept_port(state, mt, port, &message) {
                        state
                            .extensions
                            .ports
                            .0
                            .borrow_mut()
                            .insert(port, PortKind::AutoPip);
                    } else {
                        close_port(state, mt, port);
                    }
                }
                Some(PortKind::PageRelay) => {
                    if !bridge::receive(state, port, message) {
                        close_port(state, mt, port);
                    }
                }
                Some(PortKind::AutoPip) => {
                    if !auto_pip::receive_port(state, mt, port, message) {
                        close_port(state, mt, port);
                    }
                }
                None => close_port(state, mt, port),
            }
        }
        NativePortEvent::Closed => {
            let kind = state.extensions.ports.0.borrow_mut().remove(&port);
            match kind {
                Some(PortKind::PageRelay) => bridge::close_port(state, port),
                Some(PortKind::AutoPip) => auto_pip::close_port(state, mt, port),
                Some(PortKind::Waiting) | None => {}
            }
        }
    }
}

fn close_port(state: &State, mt: MainThread, port: NativePort) {
    let kind = state.extensions.ports.0.borrow_mut().remove(&port);
    match kind {
        Some(PortKind::PageRelay) => bridge::close_port(state, port),
        Some(PortKind::AutoPip) => auto_pip::close_port(state, mt, port),
        Some(PortKind::Waiting) | None => {}
    }
    let _ = port.close();
}
