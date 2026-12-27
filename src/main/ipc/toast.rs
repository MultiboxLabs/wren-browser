// The toast the page draws (components/window/toast.tsx), and its calls.
// popovers/toasts.rs says which show. src/renderer/ipc/toast.ts is the page's side.

use serde::{Deserialize, Serialize};
use wren::unstable_ui::UIText;
use wren::{Browser, Popover, WebView};

use super::{WindowRef, failed, with_browser};
use crate::app::State;
use crate::popovers::toasts;
use crate::windows::BrowserWindow;

/// The toast as the page draws it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Toast {
    /// The request's, which "toast.press" and "toast.close" name.
    id: u64,
    /// Chromium's name for it ("LinkCopied", "AddedToReadingList"), or the
    /// app's for one of its own ("UrlCopied", "Zoom").
    name: String,
    text: String,
    /// Its button's text, if it has one.
    button: Option<String>,
    /// Chromium's icon, as an icon ID, for a toast the page has none of
    /// its own for; None with a spinner in its place.
    icon: Option<String>,
    /// Something is under way: a spinner in place of its icon.
    busy: bool,
}

/// The toast's request, as the page names it.
#[derive(Deserialize)]
struct Named {
    id: u64,
}

pub fn handle(web_view: &WebView, window: &WindowRef) {
    // The toast showing, or null; "toast.state" says when it changes.
    let weak = window.clone();
    let _ = web_view.handle("toast.state", move |()| {
        with_browser(&weak, |_, browser| {
            let state = weak.state()?;
            Ok(toast(&state, browser))
        })
    });

    // Its button, as Chrome's: it does what it says, and the toast goes.
    let weak = window.clone();
    let _ = web_view.handle("toast.press", move |named: Named| {
        with_browser(&weak, |_, browser| {
            named.find(browser)?.press_toast_button().map_err(failed)
        })
    });

    // A click on it: it goes before Chromium's time for it is up.
    let weak = window.clone();
    let _ = web_view.handle("toast.close", move |named: Named| {
        with_browser(&weak, |_, browser| {
            named.find(browser)?.close().map_err(failed)
        })
    });
}

impl Named {
    // The toast, if it is still the one showing.
    fn find(&self, browser: &Browser) -> Result<Popover, String> {
        toasts::showing(browser)
            .filter(|popover| popover.id() == self.id)
            .ok_or_else(|| "The toast has gone.".into())
    }
}

/// Tells the page a toast came or went.
pub fn send_toast(state: &State, window: &BrowserWindow, browser: &Browser) {
    let _ = window
        .page
        .web_view
        .send("toast.state", &toast(state, browser));
}

/// Tells the page no toast is showing: its space has no Browser.
pub fn send_no_toast(window: &BrowserWindow) {
    let _ = window.page.web_view.send("toast.state", &None::<Toast>);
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

        let named: Named = serde_json::from_value(json!({ "id": 9 })).unwrap();
        assert_eq!(named.id, 9);
    }
}
