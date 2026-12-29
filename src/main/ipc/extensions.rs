use serde::Serialize;
use ts_rs::TS;
use wren::{Browser, WebView};

use super::contract::{contract, on, send};
use super::{WindowRef, with_browser};
use crate::app::State;
use crate::features::extensions;
use crate::features::windows::BrowserWindow;

contract! {
    /// The Browser's extensions with an action, in their order.
    call GetActions = "extensions.actions" {} -> Vec<Action>;
    event ActionsChanged = "extensions.actions" (Vec<Action>);
    /// As a click on its button: its popup opens below its anchor.
    call Click = "extensions.click" { id: String } -> ();
    /// Pins it to the address field, or unpins it; `onActions` says so.
    call SetPinned = "extensions.setPinned" { id: String, pinned: bool } -> ();
    /// Chromium's menu for it (pin, options, site access, remove), at its
    /// anchor.
    call Menu = "extensions.menu" { id: String } -> ();
}

/// An extension's action, as the page info popover lists it and the
/// address field shows it while it is pinned or popped out.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "ExtensionAction")]
pub struct Action {
    id: String,
    name: String,
    pinned: bool,
    /// Pinned by policy: it cannot be unpinned.
    force_pinned: bool,
    /// Shown in the address field although not pinned, while its popup
    /// opens, as Chrome pops its button out.
    popped_out: bool,
    /// The icon ID (`iconUrl`) of Chrome's 28-point button: the icon, with its
    /// badge.
    icon: Option<String>,
}

pub fn handle(web_view: &WebView, window: &WindowRef) {
    on(web_view, window, |page, _: GetActions| {
        with_browser(page, |_, browser| Ok(actions(&*page.state()?, browser)))
    });

    on(web_view, window, |page, of: Click| {
        with_browser(page, |_, browser| {
            browser
                .click_extension_action(&of.id)
                .map_err(|error| error.to_string())
        })
    });

    on(web_view, window, |page, set: SetPinned| {
        with_browser(page, |_, browser| {
            extensions::set_pinned(browser, &set.id, set.pinned)
        })
    });

    on(web_view, window, |page, of: Menu| {
        with_browser(page, |_, browser| {
            // TODO(Wren Runtime): pass where the click was, once the runtime
            // takes a position. Until then a right click in page info's popover
            // opens the menu at the address field's button instead.
            browser
                .show_extension_action_menu(&of.id)
                .map_err(|error| error.to_string())
        })
    });
}

/// Tells the page the extensions' actions changed: which there are, their
/// pins, icons or badges.
pub fn send_extensions(state: &State, window: &BrowserWindow, browser: &Browser) {
    send::<ActionsChanged>(&window.page.web_view, &actions(state, browser));
}

/// Tells the page there are no extensions' buttons: its space has no
/// Browser.
pub fn send_no_extensions(window: &BrowserWindow) {
    send::<ActionsChanged>(&window.page.web_view, &Vec::new());
}

fn actions(app: &State, browser: &Browser) -> Vec<Action> {
    browser
        .extension_actions()
        .unwrap_or_default()
        .into_iter()
        .map(|action| {
            let icon = browser
                .extension_action_icon_png(&action.id, 28, 2.0, true)
                .map(|png| app.pages.icons.id(png));
            Action {
                id: action.id,
                name: action.name,
                pinned: action.state.pinned || action.state.force_pinned,
                force_pinned: action.state.force_pinned,
                popped_out: action.state.popped_out,
                icon,
            }
        })
        .collect()
}
