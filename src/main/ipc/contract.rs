// How a call or a message is declared, once, for both sides: `contract!`
// makes the types a handler and a sender must fit, and `bun run codegen:ipc`
// (scripts/generate/ipc.ts) writes the pages' side from the same
// declarations: `src/renderer/ipc/client.ts` for WebView pages and
// `src/renderer/ipc/relay.ts` for relayed `wren://` tab pages. A handler is
// registered and a message sent only through the functions here.
//
// By default a `contract!` is WebView-only (`WebViewCall` / `WebViewEvent`).
// To expose calls over Wren Components' tab-page relay, declare the transport
// explicitly at the top of `contract!`:
//
// - `transport: relay(&crate::pages::SOME_PAGE);` (relayed tab page only)
// - `transport: webview + relay(&crate::pages::MIGRATE);` (both transports)

use std::cell::Cell;
use std::rc::Rc;

use serde::Serialize;
use serde::de::DeserializeOwned;
use wren::WebView;

use crate::app::State;
use crate::features::extensions::bridge::{self, Here};
use crate::pages::Page;

/// A call a page makes: the value itself is what the page passed.
pub trait Call: DeserializeOwned + 'static {
    const NAME: &'static str;
    type Answer: Serialize + 'static;
}

/// A message the app sends a page.
pub trait Event {
    const NAME: &'static str;
    type Value: Serialize;
}

/// Marker for calls allowed over a native app `WebView` (`wren.invoke`).
pub trait WebViewCall: Call {}

/// Marker for events allowed over a native app `WebView` (`wren.on`).
pub trait WebViewEvent: Event {}

/// Marker for calls allowed over Wren Components' tab-page relay.
pub trait RelayedCall: Call {}

/// Marker for events allowed over Wren Components' tab-page relay.
pub trait RelayedEvent: Event {}

/// Declares a file's calls and messages:
///
/// ```ignore
/// contract! {
///     /// Mutes a tab, or unmutes it.
///     call SetMuted = "browser.setMuted" { id: i32, muted: bool } -> ();
///     /// The colour along the top of a tab's page changed.
///     event TopColourChanged = "browser.topColour" (TopColour);
/// }
/// ```
///
/// A name is the client's object, then its method: the page calls
/// `browser.setMuted(id, muted)` and hears `browser.onTopColour(listener)`.
/// Its comment is the method's in the client too. A type that crosses
/// derives `TS`, and no two that do share a name.
macro_rules! contract {
    (
        transport: webview + relay($page:expr);
        $(
            $(#[doc = $doc:literal])*
            $kind:ident $marker:ident = $name:literal $body:tt $(-> $answer:ty)?;
        )*
    ) => {
        contract!(@items [both, Some($page)] $(
            $(#[doc = $doc])*
            $kind $marker = $name $body $(-> $answer)?;
        )*);
    };
    (
        transport: relay($page:expr);
        $(
            $(#[doc = $doc:literal])*
            $kind:ident $marker:ident = $name:literal $body:tt $(-> $answer:ty)?;
        )*
    ) => {
        contract!(@items [relay, Some($page)] $(
            $(#[doc = $doc])*
            $kind $marker = $name $body $(-> $answer)?;
        )*);
    };
    ($(
        $(#[doc = $doc:literal])*
        $kind:ident $marker:ident = $name:literal $body:tt $(-> $answer:ty)?;
    )*) => {
        contract!(@items [webview, None] $(
            $(#[doc = $doc])*
            $kind $marker = $name $body $(-> $answer)?;
        )*);
    };
    (@items [$transport:ident, $page:expr] $(
        $(#[doc = $doc:literal])*
        $kind:ident $marker:ident = $name:literal $body:tt $(-> $answer:ty)?;
    )*) => {
        $( contract!(@declare $transport $kind [$($doc),*] $marker $name $body [$($answer)?]); )*

        /// What this file declares, for the client's generator.
        #[cfg(test)]
        pub const CONTRACT: &[$crate::ipc::contract::tests::Entry] = &[
            $( contract!(@entry $transport $page, $kind [$($doc),*] $name $body [$($answer)?]) ),*
        ];
    };
    (@declare $transport:ident call [$($doc:literal),*] $marker:ident $name:literal
        { $($param:ident: $ty:ty),* $(,)? } [$answer:ty]) => {
        $(#[doc = $doc])*
        #[derive(serde::Deserialize)]
        #[serde(rename_all = "camelCase")]
        pub struct $marker { $(pub $param: $ty),* }

        impl $crate::ipc::contract::Call for $marker {
            const NAME: &'static str = $name;
            type Answer = $answer;
        }
        contract!(@mark_call $transport $marker);
    };
    (@declare $transport:ident event [$($doc:literal),*] $marker:ident $name:literal ($ty:ty) []) => {
        $(#[doc = $doc])*
        pub enum $marker {}

        impl $crate::ipc::contract::Event for $marker {
            const NAME: &'static str = $name;
            type Value = $ty;
        }
        contract!(@mark_event $transport $marker);
    };
    (@mark_call webview $marker:ident) => {
        impl $crate::ipc::contract::WebViewCall for $marker {}
    };
    (@mark_call relay $marker:ident) => {
        impl $crate::ipc::contract::RelayedCall for $marker {}
    };
    (@mark_call both $marker:ident) => {
        impl $crate::ipc::contract::WebViewCall for $marker {}
        impl $crate::ipc::contract::RelayedCall for $marker {}
    };
    (@mark_event webview $marker:ident) => {
        impl $crate::ipc::contract::WebViewEvent for $marker {}
    };
    (@mark_event relay $marker:ident) => {
        impl $crate::ipc::contract::RelayedEvent for $marker {}
    };
    (@mark_event both $marker:ident) => {
        impl $crate::ipc::contract::WebViewEvent for $marker {}
        impl $crate::ipc::contract::RelayedEvent for $marker {}
    };
    (@entry $transport:ident $page:expr, call [$($doc:literal),*] $name:literal
        { $($param:ident: $ty:ty),* $(,)? } [$answer:ty]) => {
        $crate::ipc::contract::tests::Entry {
            kind: "call",
            transport: stringify!($transport),
            relay_page: $page,
            name: $name,
            docs: &[$($doc),*],
            params: |_types| vec![$((stringify!($param), _types.name::<$ty>())),*],
            value: |types| types.name::<$answer>(),
        }
    };
    (@entry $transport:ident $page:expr, event [$($doc:literal),*] $name:literal ($ty:ty) []) => {
        $crate::ipc::contract::tests::Entry {
            kind: "event",
            transport: stringify!($transport),
            relay_page: $page,
            name: $name,
            docs: &[$($doc),*],
            params: |_| Vec::new(),
            value: |types| types.name::<$ty>(),
        }
    };
}
pub(super) use contract;

/// Answers a call, then or later: its value, or why there is none. One
/// dropped with no answer fails the call.
pub struct Answer<C: Call>(Box<dyn FnOnce(Result<C::Answer, String>)>);

impl<C: Call> Answer<C> {
    pub fn give(self, result: Result<C::Answer, String>) {
        (self.0)(result);
    }
}

/// Answers a WebView page's call at once. `page` is what the handler finds its
/// page with (page.rs), which it is given each time.
pub fn on<C: WebViewCall, P: Clone + 'static>(
    web_view: &WebView,
    page: &P,
    handler: impl Fn(&P, C) -> Result<C::Answer, String> + 'static,
) {
    on_later(web_view, page, move |page, call: C, answer| {
        answer.give(handler(page, call));
    });
}

/// `on`, for a WebView call whose answer may come later.
pub fn on_later<C: WebViewCall, P: Clone + 'static>(
    web_view: &WebView,
    page: &P,
    handler: impl Fn(&P, C, Answer<C>) + 'static,
) {
    on_later_try(web_view, page, move |page, call, answer| {
        handler(page, call, answer);
        Ok(())
    });
}

/// `on_later`, where the setup before handing `answer` to a callback may fail
/// synchronously: returning `Err(error)` fails the call with `error` unless
/// `answer` already replied (first reply wins).
pub fn on_later_try<C: WebViewCall, P: Clone + 'static>(
    web_view: &WebView,
    page: &P,
    handler: impl Fn(&P, C, Answer<C>) -> Result<(), String> + 'static,
) {
    let page = page.clone();
    let _ = web_view.handle_call(C::NAME, move |call| {
        let asked = call.value::<C>();
        // A page that went before its answer is no error.
        let reply = move |result: Result<C::Answer, String>| {
            let _ = match result {
                Ok(value) => call.answer(&value),
                Err(error) => call.fail(&error),
            };
        };
        match asked {
            Ok(asked) => {
                run_later_try(reply, |answer| handler(&page, asked, Answer(answer)));
            }
            Err(error) => reply(Err(not_taken(&error.to_string()))),
        }
    });
}

fn run_later_try<A, R>(
    reply: R,
    handler: impl FnOnce(Box<dyn FnOnce(Result<A, String>)>) -> Result<(), String>,
) where
    R: FnOnce(Result<A, String>) + 'static,
{
    let slot = Rc::new(Cell::new(Some(reply)));
    let answer_slot = slot.clone();
    let answer = Box::new(move |result: Result<A, String>| {
        if let Some(reply) = answer_slot.take() {
            reply(result);
        }
    });
    if let Err(error) = handler(answer)
        && let Some(reply) = slot.take()
    {
        reply(Err(error));
    }
}

/// Registers a relayed call for `page` in a tab, carried by Wren Components
/// (extensions/bridge.rs). Only calls declared with `transport: relay(...)` or
/// `transport: webview + relay(...)` compile here.
pub fn on_later_in_tab<C: RelayedCall>(
    state: &State,
    page: &'static Page,
    handler: impl Fn(Here, C, Answer<C>) + 'static,
) {
    debug_assert!(
        page.relayed,
        "page `{}` must have relayed: true in pages/mod.rs",
        page.host
    );
    bridge::handle_call(state, page, C::NAME, move |call| {
        let (here, asked) = (call.here(), call.args::<C>());
        let answer = Answer(Box::new(move |result| call.answer(result)));
        match asked {
            Ok(asked) => handler(here, asked, answer),
            Err(error) => answer.give(Err(not_taken(&error))),
        }
    });
}

fn not_taken(error: &str) -> String {
    format!("The call's value is not what the app takes: {error}")
}

/// Sends a WebView page a message. A page that has gone, or has yet to load,
/// misses it, which is no error.
pub fn send<E: WebViewEvent>(web_view: &WebView, value: &E::Value) {
    let _ = web_view.send(E::NAME, value);
}

/// `send`, which answers how long the message is, for a performance run to
/// count.
pub fn send_measured<E: WebViewEvent>(web_view: &WebView, value: &E::Value) -> usize {
    let Ok(json) = serde_json::to_string(value) else {
        return 0;
    };
    let _ = web_view.send_json(E::NAME, Some(&json));
    json.len()
}

/// Sends an event to every open relayed tab of `page`. Only events declared
/// with `transport: relay(...)` or `transport: webview + relay(...)` compile.
pub fn send_in_tabs<E: RelayedEvent>(state: &State, page: &Page, value: &E::Value) {
    debug_assert!(
        page.relayed,
        "page `{}` must have relayed: true in pages/mod.rs",
        page.host
    );
    bridge::send(state, page, E::NAME, value);
}

#[cfg(test)]
pub mod tests {
    use std::any::TypeId;
    use std::collections::{BTreeMap, BTreeSet, HashSet};

    use serde_json::json;
    use ts_rs::{Config, TS, TypeVisitor};

    use crate::ipc::{
        ad_block, analytics, anchors, browser, canvas, default_browser, downloads, extensions,
        find, groups, items, library, media, menu, migrate, omnibox, onboarding, peeks, perf,
        permission, pins, profile_move, profiles, quit, recovery, settings, shortcuts, side_panel,
        sidebar, site, spaces, splits, tab_switcher, tabs, toast, update, visualiser, window,
    };
    use crate::pages::{self, Page};

    /// Every file with a `contract!`, and what it declares.
    const FILES: &[(&str, &[Entry])] = &[
        ("ad_block", ad_block::CONTRACT),
        ("analytics", analytics::CONTRACT),
        ("anchors", anchors::CONTRACT),
        ("browser", browser::CONTRACT),
        ("canvas", canvas::CONTRACT),
        ("default_browser", default_browser::CONTRACT),
        ("downloads", downloads::CONTRACT),
        ("extensions", extensions::CONTRACT),
        ("find", find::CONTRACT),
        ("groups", groups::CONTRACT),
        ("items", items::CONTRACT),
        ("library", library::CONTRACT),
        ("media", media::CONTRACT),
        ("menu", menu::CONTRACT),
        ("migrate", migrate::CONTRACT),
        ("omnibox", omnibox::CONTRACT),
        ("onboarding", onboarding::CONTRACT),
        ("peeks", peeks::CONTRACT),
        ("perf", perf::CONTRACT),
        ("permission", permission::CONTRACT),
        ("pins", pins::CONTRACT),
        ("profile_move", profile_move::CONTRACT),
        ("profiles", profiles::CONTRACT),
        ("quit", quit::CONTRACT),
        ("recovery", recovery::CONTRACT),
        ("settings", settings::CONTRACT),
        ("shortcuts", shortcuts::CONTRACT),
        ("side_panel", side_panel::CONTRACT),
        ("sidebar", sidebar::CONTRACT),
        ("site", site::CONTRACT),
        ("spaces", spaces::CONTRACT),
        ("splits", splits::CONTRACT),
        ("tab_switcher", tab_switcher::CONTRACT),
        ("tabs", tabs::CONTRACT),
        ("toast", toast::CONTRACT),
        ("update", update::CONTRACT),
        ("visualiser", visualiser::CONTRACT),
        ("window", window::CONTRACT),
    ];

    /// Where the generator asks for the contract, as JSON.
    const OUT: &str = "WREN_IPC_CONTRACT";

    /// A call or a message, as the client's generator needs it.
    pub struct Entry {
        pub kind: &'static str,
        pub transport: &'static str,
        pub relay_page: Option<&'static Page>,
        pub name: &'static str,
        pub docs: &'static [&'static str],
        /// What a call takes, each by name, with its TypeScript type.
        pub params: fn(&mut Types) -> Vec<(&'static str, String)>,
        /// The TypeScript type of a call's answer, or of a message.
        pub value: fn(&mut Types) -> String,
    }

    /// The types that cross, each declared in TypeScript, by name.
    pub struct Types {
        config: Config,
        declared: BTreeMap<String, String>,
        seen: HashSet<TypeId>,
    }

    impl Types {
        /// `T`'s name in TypeScript, once it and all it is made of are
        /// declared.
        pub fn name<T: TS + 'static + ?Sized>(&mut self) -> String {
            self.visit::<T>();
            T::name(&self.config)
        }
    }

    impl TypeVisitor for Types {
        fn visit<T: TS + 'static + ?Sized>(&mut self) {
            if !self.seen.insert(TypeId::of::<T>()) {
                return;
            }
            // A number or a list has no declaration of its own.
            if T::output_path().is_some() {
                let name = T::ident(&self.config);
                let docs = T::docs().unwrap_or_default();
                let text = format!("{docs}export {}", T::decl(&self.config));
                let old = self.declared.insert(name.clone(), text);
                assert!(old.is_none(), "two types that cross are named {name}");
            }
            T::visit_dependencies(self);
            T::visit_generics(self);
        }
    }

    // As serde's `rename_all = "camelCase"` names a call's fields.
    fn camel_case(name: &str) -> String {
        let mut words = name.split('_');
        let first = words.next().unwrap_or_default().to_owned();
        words.fold(first, |name, word| {
            let (initial, rest) = word.split_at(1);
            name + &initial.to_uppercase() + rest
        })
    }

    #[test]
    fn on_later_try_slot_sends_sync_error_and_first_reply_wins() {
        use std::cell::RefCell;
        use std::rc::Rc;

        type ReplyFn = Box<dyn FnOnce(Result<i32, String>)>;
        type SavedReply = Rc<RefCell<Option<ReplyFn>>>;

        // 1. Synchronous Err before callback runs fails the call, and any late
        //    callback invocation is ignored.
        let replies: Rc<RefCell<Vec<Result<i32, String>>>> = Rc::default();
        let saved: SavedReply = Rc::default();
        let r = replies.clone();
        let s = saved.clone();
        super::run_later_try(
            move |result| r.borrow_mut().push(result),
            move |answer| {
                *s.borrow_mut() = Some(answer);
                Err("menu failed".into())
            },
        );
        assert_eq!(*replies.borrow(), vec![Err("menu failed".into())]);
        (saved.borrow_mut().take().unwrap())(Ok(99));
        assert_eq!(*replies.borrow(), vec![Err("menu failed".into())]);

        // 2. If callback replies synchronously before Err returns, first reply wins.
        let replies: Rc<RefCell<Vec<Result<i32, String>>>> = Rc::default();
        let r = replies.clone();
        super::run_later_try(
            move |result| r.borrow_mut().push(result),
            move |answer| {
                answer(Ok(42));
                Err("ignored late error".into())
            },
        );
        assert_eq!(*replies.borrow(), vec![Ok(42)]);

        // 3. Normal async path: handler returns Ok(()) and callback replies later.
        let replies: Rc<RefCell<Vec<Result<i32, String>>>> = Rc::default();
        let saved: SavedReply = Rc::default();
        let r = replies.clone();
        let s = saved.clone();
        super::run_later_try(
            move |result| r.borrow_mut().push(result),
            move |answer| {
                *s.borrow_mut() = Some(answer);
                Ok(())
            },
        );
        assert!(replies.borrow().is_empty());
        (saved.borrow_mut().take().unwrap())(Ok(7));
        assert_eq!(*replies.borrow(), vec![Ok(7)]);
    }

    #[test]
    fn a_call_takes_the_names_the_client_passes() {
        assert_eq!(camel_case("profile_id"), "profileId");
        let asked = json!({ (camel_case("profile_id")): "Default", "enabled": true });
        let set: ad_block::SetAdBlock = serde_json::from_value(asked).unwrap();
        assert!(set.profile_id == "Default" && set.enabled);
        // A call that takes nothing is passed an empty object.
        assert!(serde_json::from_value::<find::GetFind>(json!({})).is_ok());
    }

    #[test]
    fn every_file_with_a_contract_is_listed() {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/src/main/ipc");
        let with_one: BTreeSet<String> = std::fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.is_file())
            .filter(|path| {
                let source = std::fs::read_to_string(path).unwrap();
                source.lines().any(|line| line == "contract! {")
            })
            .map(|path| path.file_stem().unwrap().to_str().unwrap().to_owned())
            .collect();
        let listed: BTreeSet<String> = FILES.iter().map(|(file, _)| (*file).to_owned()).collect();
        assert_eq!(with_one, listed);
    }

    /// Checks the whole contract, and writes it for scripts/generate/ipc.ts,
    /// which runs this test by name and says where.
    #[test]
    fn the_contract_is_whole() {
        let mut types = Types {
            // A 64-bit number crosses as JSON's, so the page has a number.
            config: Config::new().with_large_int("number"),
            declared: BTreeMap::new(),
            seen: HashSet::new(),
        };
        let mut names = HashSet::new();
        let mut relayed_hosts = BTreeSet::new();
        let mut entries = Vec::new();
        for entry in FILES.iter().flat_map(|(_, entries)| *entries) {
            let Entry {
                kind,
                transport,
                relay_page,
                name,
                ..
            } = entry;
            assert!(names.insert((kind, name)), "two {kind}s are named {name}");
            assert_eq!(name.split('.').count(), 2, "{name} is no object and method");
            if let Some(page) = relay_page {
                assert!(
                    page.relayed,
                    "contract `{name}` relays to page `{}`, which does not have relayed: true in pages/mod.rs",
                    page.host
                );
                relayed_hosts.insert(page.host);
            }
            let params: Vec<_> = (entry.params)(&mut types)
                .into_iter()
                .map(|(name, ty)| json!({ "name": camel_case(name), "type": ty }))
                .collect();
            let docs: Vec<&str> = entry.docs.iter().map(|line| line.trim()).collect();
            entries.push(json!({
                "kind": kind,
                "transport": transport,
                "name": name,
                "docs": docs.join("\n"),
                "params": params,
                "value": (entry.value)(&mut types),
            }));
        }
        let expected_relayed: BTreeSet<&str> = pages::PAGES
            .iter()
            .filter(|page| page.relayed)
            .map(|page| page.host)
            .collect();
        assert_eq!(
            relayed_hosts, expected_relayed,
            "relayed pages in pages/mod.rs and contract! declarations must match"
        );
        if let Some(path) = std::env::var_os(OUT) {
            let types: Vec<&String> = types.declared.values().collect();
            let contract = json!({ "types": types, "entries": entries });
            std::fs::write(path, contract.to_string()).unwrap();
        }
    }
}
