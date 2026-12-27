// A page's request for permissions, as the page draws it: a prompt off the
// page info button (components/address/permission-prompt.tsx), or a dot on
// the button for a quiet request; and its answer. popovers/permission_prompt.rs says
// when it shows.

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use wren::unstable_ui::UIText;
use wren::{Browser, PermissionAnswer, PermissionQuiet, WebView};

use super::contract::{contract, on, send};
use super::{WindowRef, with_browser};
use crate::features::popovers::permission_prompt;
use crate::features::windows::BrowserWindow;

contract! {
    /// Null while no request is open.
    call GetState = "permission.state" {} -> Option<PermissionPrompt>;
    event StateChanged = "permission.state" (Option<PermissionPrompt>);
    /// Answers the request, which closes; `onState` follows. An Allow too soon
    /// after it opened fails, and it stays, as Chrome ignores such a click.
    call AnswerRequest = "permission.answer" { id: String, answer: Answer } -> ();
    /// A quiet request's full prompt, which comes as a new request.
    call ShowFull = "permission.showFull" { id: String } -> ();
}

/// A page's request for permissions, which the page draws as a prompt off page
/// info in place of Chromium's.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PermissionPrompt {
    /// The request's, which `permission.answer` names; as text, a u64 a JS
    /// number cannot hold. A request made again is a new one.
    id: String,
    /// Chrome's title: "example.com wants to".
    title: String,
    permissions: Vec<Requested>,
    /// "Allow this time" is offered for every one of them.
    can_allow_once: bool,
    /// Chromium wants it quiet: the site asked with no click, is known for
    /// abusive requests, or is predicted to be blocked, or you chose quieter
    /// messaging. The button shows a dot, and `showFull` asks for the full
    /// prompt.
    quiet: bool,
}

/// One permission asked for.
#[derive(Serialize, TS)]
#[ts(rename = "RequestedPermission")]
pub struct Requested {
    /// Chromium's name for it: "geolocation", "media-stream-camera".
    id: String,
    /// Chrome's line for it: "Know your location".
    label: String,
}

/// The user's answer to a request.
#[derive(Clone, Copy, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(rename = "PermissionAnswer")]
pub enum Answer {
    Allow,
    AllowOnce,
    Block,
    /// Closes the request with no answer, as Chrome's close button does.
    Dismiss,
}

pub fn handle(web_view: &WebView, window: &WindowRef) {
    on(web_view, window, |page, _: GetState| {
        with_browser(page, |_, browser| Ok(prompt(browser)))
    });

    on(web_view, window, |page, given: AnswerRequest| {
        with_browser(page, |_, browser| {
            let chosen = match given.answer {
                Answer::Allow => PermissionAnswer::Allow,
                Answer::AllowOnce => PermissionAnswer::AllowThisTime,
                Answer::Block => PermissionAnswer::Block,
                Answer::Dismiss => PermissionAnswer::Dismiss,
            };
            permission_prompt::named(browser, &given.id)?
                .answer_permission_prompt(chosen)
                .map_err(|error| error.to_string())
        })
    });

    on(web_view, window, |page, of: ShowFull| {
        with_browser(page, |_, browser| {
            permission_prompt::named(browser, &of.id)?
                .show_full_permission_prompt()
                .map_err(|error| error.to_string())
        })
    });
}

/// Tells the page a request came or went.
pub fn send_permission(window: &BrowserWindow, browser: &Browser) {
    send::<StateChanged>(&window.page.web_view, &prompt(browser));
}

/// Tells the page no request is open: its space has no Browser.
pub fn send_no_permission(window: &BrowserWindow) {
    send::<StateChanged>(&window.page.web_view, &None);
}

fn prompt(browser: &Browser) -> Option<PermissionPrompt> {
    let popover = permission_prompt::open(browser)?;
    let prompt = popover.permission_prompt().ok()?;
    Some(PermissionPrompt {
        id: popover.id().to_string(),
        title: popover.ui_text(UIText::Title),
        permissions: prompt
            .permission_ids
            .into_iter()
            .enumerate()
            .map(|(index, id)| Requested {
                id,
                label: popover.permission_text(index, UIText::Label),
            })
            .collect(),
        can_allow_once: prompt.can_allow_this_time,
        quiet: prompt.quiet != PermissionQuiet::NotQuiet,
    })
}
