// The toast the page draws (components/window/toast.tsx), and its calls.
// popovers/toasts.rs says which show.

use serde::Serialize;
use ts_rs::TS;
use wren::unstable_ui::UIText;
use wren::{Browser, Popover, WebView};

use super::contract::{contract, on, send};
use super::{WindowRef, with_browser};
use crate::app::State;
use crate::features::popovers::toasts;
use crate::features::windows::BrowserWindow;

contract! {
    /// Null while none is showing; Chromium decides when each goes.
    call GetState = "toast.state" {} -> Option<Toast>;
    event StateChanged = "toast.state" (Option<Toast>);
    /// Its button, as Chrome's: it does what it says, and the toast goes.
    call Press = "toast.press" { id: u64 } -> ();
    /// Closes it before Chromium's time for it is up; `onState` follows.
    call Close = "toast.close" { id: u64 } -> ();
}

/// The toast showing, Chromium's or the app's own, which the page draws in
/// place of Chromium's.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Toast {
    /// The request's, which `toast.press` and `toast.close` name. A toast
    /// shown again is a new one.
    id: u64,
    /// Chromium's name for it ("LinkCopied", "AddedToReadingList"), or the
    /// app's for one of its own ("UrlCopied", "Zoom").
    name: String,
    text: String,
    /// Its button's text, if it has one.
    button: Option<String>,
    /// Chromium's icon, as an icon ID (`iconUrl`), for a toast the page has none of
    /// its own for; null with a spinner in its place.
    icon: Option<String>,
    /// Something is under way: a spinner in place of its icon.
    busy: bool,
}

pub fn handle(web_view: &WebView, window: &WindowRef) {
    on(web_view, window, |page, _: GetState| {
        with_browser(page, |_, browser| Ok(toast(&*page.state()?, browser)))
    });

    on(web_view, window, |page, of: Press| {
        with_browser(page, |_, browser| {
            named(browser, of.id)?
                .press_toast_button()
                .map_err(|error| error.to_string())
        })
    });

    on(web_view, window, |page, of: Close| {
        with_browser(page, |_, browser| {
            named(browser, of.id)?
                .close()
                .map_err(|error| error.to_string())
        })
    });
}

// The toast the page names, if it is still the one showing.
fn named(browser: &Browser, id: u64) -> Result<Popover, String> {
    toasts::showing(browser)
        .filter(|popover| popover.id() == id)
        .ok_or_else(|| "The toast has gone.".into())
}

/// Tells the page a toast came or went.
pub fn send_toast(state: &State, window: &BrowserWindow, browser: &Browser) {
    send::<StateChanged>(&window.page.web_view, &toast(state, browser));
}

/// Tells the page no toast is showing: its space has no Browser.
pub fn send_no_toast(window: &BrowserWindow) {
    send::<StateChanged>(&window.page.web_view, &None);
}

fn toast(app: &State, browser: &Browser) -> Option<Toast> {
    let popover = toasts::showing(browser)?;
    let info = popover.toast().ok()?;
    let text = popover.ui_text(UIText::Title);
    Some(Toast {
        id: popover.id(),
        name: info.name,
        button: info
            .has_button
            .then(|| popover.ui_text(UIText::Accept))
            .filter(|label| !label.is_empty()),
        icon: popover
            .toast_icon_png(16, 2.0)
            .map(|png| app.pages.icons.id(png)),
        busy: info.has_throbber,
        text,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn toast_json_shape() {
        let toast = Toast {
            id: 9,
            name: "UrlCopied".into(),
            text: "Link copied".into(),
            button: Some("Undo".into()),
            icon: None,
            busy: false,
        };
        assert_eq!(
            serde_json::to_value(&toast).unwrap(),
            json!({
                "id": 9,
                "name": "UrlCopied",
                "text": "Link copied",
                "button": "Undo",
                "icon": null,
                "busy": false
            })
        );
    }
}
