// A page's request for permissions, as the page draws it: a prompt off the
// page info button (components/address/permission-prompt.tsx), or a dot on
// the button for a quiet request; and its answer. popovers/permission_prompt.rs says
// when it shows. src/renderer/ipc/permission.ts is the page's side.

use serde::{Deserialize, Serialize};
use wren::unstable_ui::UIText;
use wren::{Browser, PermissionAnswer, PermissionQuiet, WebView};

use super::{WindowRef, failed, with_browser};
use crate::popovers::permission_prompt;
use crate::windows::BrowserWindow;

/// The open request, as the page draws it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PermissionPrompt {
    /// The request's, which "permission.answer" names.
    id: u64,
    /// Chrome's title: "example.com wants to".
    title: String,
    permissions: Vec<Requested>,
    /// "Allow this time" is offered for every one of them.
    can_allow_once: bool,
    /// Chromium wants it quiet: the site asked with no click, is known for
    /// abusive requests, or is predicted to be blocked, or you chose quieter
    /// messaging. The button shows a dot, and "permission.showFull" asks
    /// for the full prompt.
    quiet: bool,
}

/// One permission asked for.
#[derive(Serialize)]
struct Requested {
    /// Chromium's name for it: "geolocation", "media-stream-camera".
    id: String,
    /// Chrome's line for it: "Know your location".
    label: String,
}

/// A request, as the page names it.
#[derive(Deserialize)]
struct Named {
    id: u64,
}

/// What "permission.answer" takes.
#[derive(Deserialize)]
struct Answer {
    id: u64,
    /// "allow", "allow-once", "block", or "dismiss" to close it with none.
    answer: String,
}

pub fn handle(web_view: &WebView, window: &WindowRef) {
    // The open request, or null; "permission.state" says when it changes.
    let weak = window.clone();
    let _ = web_view.handle("permission.state", move |()| {
        with_browser(&weak, |_, browser| Ok(prompt(browser)))
    });

    // An answer, and the request closes. An Allow too soon after it opened
    // fails, and the request stays, as Chrome ignores such a click.
    let weak = window.clone();
    let _ = web_view.handle("permission.answer", move |answer: Answer| {
        with_browser(&weak, |_, browser| {
            let chosen = match answer.answer.as_str() {
                "allow" => PermissionAnswer::Allow,
                "allow-once" => PermissionAnswer::AllowThisTime,
                "block" => PermissionAnswer::Block,
                "dismiss" => PermissionAnswer::Dismiss,
                _ => return Err("There is no such answer.".into()),
            };
            permission_prompt::named(browser, answer.id)?
                .answer_permission_prompt(chosen)
                .map_err(failed)
        })
    });

    // A quiet request's full prompt, which comes as a new request.
    let weak = window.clone();
    let _ = web_view.handle("permission.showFull", move |named: Named| {
        with_browser(&weak, |_, browser| {
            permission_prompt::named(browser, named.id)?
                .show_full_permission_prompt()
                .map_err(failed)
        })
    });
}

/// Tells the page a request came or went.
pub fn send_permission(window: &BrowserWindow, browser: &Browser) {
    let _ = window
        .page
        .web_view
        .send("permission.state", &prompt(browser));
}

/// Tells the page no request is open: its space has no Browser.
pub fn send_no_permission(window: &BrowserWindow) {
    let _ = window
        .page
        .web_view
        .send("permission.state", &None::<PermissionPrompt>);
}

fn prompt(browser: &Browser) -> Option<PermissionPrompt> {
    let popover = permission_prompt::open(browser)?;
    let prompt = popover.permission_prompt().ok()?;
    Some(PermissionPrompt {
        id: popover.id(),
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
