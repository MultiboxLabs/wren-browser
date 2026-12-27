// Whether Wren is the browser macOS opens web links with, and asking the user
// to make it so, as the Library's card, the Settings window and onboarding
// do. macOS asks the user itself. Wren asks again each time the app becomes
// active, so a change made in System Settings is seen too;
// `defaultBrowser.changed` tells every window and the Settings window either
// way.

use serde::Serialize;
use ts_rs::TS;
use wren::{DefaultBrowserState, MainThread, WebView};

use super::broadcast_with_settings_window;
use super::contract::{contract, on_later_try};
use super::page::PageRef;
use crate::app::State;
use crate::features::settings;

contract! {
    /// Whether Wren is the default browser now.
    call Get = "defaultBrowser.get" {} -> DefaultBrowser;
    /// Asks the user, through macOS's own prompt, and answers once it goes
    /// with what they chose. Every page hears of the change after.
    call Set = "defaultBrowser.set" {} -> DefaultBrowser;
    /// It changed: here, in another window, or in System Settings.
    event Changed = "defaultBrowser.changed" (DefaultBrowser);
}

/// Whether Wren is the browser macOS opens web links with.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DefaultBrowser {
    /// Null while macOS does not say.
    is_default: Option<bool>,
    /// The user may make it so: not where policy forbids it.
    can_set: bool,
}

impl DefaultBrowser {
    fn of(state: DefaultBrowserState) -> DefaultBrowser {
        DefaultBrowser {
            is_default: match state.state {
                wren::DefaultBrowser::Yes => Some(true),
                wren::DefaultBrowser::No => Some(false),
                wren::DefaultBrowser::Unknown => None,
            },
            can_set: state.can_set,
        }
    }
}

pub fn handle(web_view: &WebView, page: &impl PageRef, mt: MainThread) {
    on_later_try(web_view, page, move |page, _: Get, answer| {
        let state = page.app()?;
        settings::default_browser_state(&state, mt, move |result| {
            answer.give(result.map(DefaultBrowser::of));
        });
        Ok(())
    });

    on_later_try(web_view, page, move |page, _: Set, answer| {
        let state = page.app()?;
        settings::set_default_browser(&state, mt, move |result| {
            answer.give(result.map(DefaultBrowser::of));
        });
        Ok(())
    });
}

/// Tells every window's page and the Settings window's whether Wren is the
/// default browser, as it changed (`settings::check_default_browser`).
pub fn broadcast_default_browser(state: &State, default: DefaultBrowserState) {
    broadcast_with_settings_window::<Changed>(state, &DefaultBrowser::of(default));
}
