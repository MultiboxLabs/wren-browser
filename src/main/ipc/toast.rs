// The toast showing: Chromium's ("Link copied") or the app's own (Copy
// URL's, the zoom level's), which come through the Browser's toast queue
// alike. The app answers their requests with its own (`App::popover`), which
// the page draws (pages/ui/toast.tsx); Chromium still decides when each goes.

use std::rc::Rc;

use serde::{Deserialize, Serialize};
use wren::unstable_ui::UIText;
use wren::{
    Browser, Error, MainThread, Popover, PopoverAnswer, PopoverKind, PopoverRequest, ToastOptions,
    WebView,
};

use super::{WindowRef, failed, with_browser};
use crate::app::{State, strings};
use crate::windows::BrowserWindow;

/// The app's own toasts.
#[derive(Clone, Copy)]
pub enum OwnToast {
    UrlCopied,
    /// The active tab's zoom level, as Chrome shows it ("110%"): one for
    /// each change, in place of Chromium's zoom bubble.
    Zoom(i32),
    /// Check for Updates… found nothing new.
    UpToDate,
    /// Check for Updates… could not reach the updates.
    UpdateCheckFailed,
}

impl OwnToast {
    fn text(self) -> String {
        match self {
            OwnToast::UrlCopied => strings::toasts::own::URL_COPIED.into(),
            OwnToast::Zoom(percent) => strings::toasts::own::zoom(percent),
            OwnToast::UpToDate => strings::toasts::own::UP_TO_DATE.into(),
            OwnToast::UpdateCheckFailed => strings::toasts::own::CHECK_FAILED.into(),
        }
    }

    // Its name, which Chromium reports as the toast's, and the page draws
    // its icon by, as by Chromium's names for its own. None is Chromium's.
    fn name(self) -> &'static str {
        match self {
            OwnToast::UrlCopied => "UrlCopied",
            OwnToast::Zoom(_) => "Zoom",
            OwnToast::UpToDate => "UpToDate",
            OwnToast::UpdateCheckFailed => "UpdateCheckFailed",
        }
    }
}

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
        open(browser)
            .filter(|popover| popover.id() == self.id)
            .ok_or_else(|| "The toast has gone.".into())
    }
}

/// Shows one of the app's toasts, as Chromium shows its own.
pub fn show_toast(browser: &Browser, toast: OwnToast) -> Result<(), Error> {
    browser.show_toast(&ToastOptions {
        text: toast.text(),
        name: Some(toast.name().into()),
        ..Default::default()
    })
}

/// Chromium's zoom bubble, for `App::popover`: the zoom is a toast of the
/// app's instead ("110%"), one for each change, through the Browser's toast
/// queue as the rest, once Chromium's call is over. Chromium's bubble does
/// not show.
pub fn show_zoom_bubble(mt: MainThread, request: &PopoverRequest) -> PopoverAnswer {
    let browser = request.browser.clone();
    mt.later(move |_| {
        if let Ok(zoom) = browser.zoom_state() {
            let _ = show_toast(&browser, OwnToast::Zoom(zoom.percent));
        }
    });
    PopoverAnswer::None
}

/// A toast Chromium asks to show, its own or the app's, for `App::popover`:
/// the page draws it, at the window's top right, and hears of it once
/// Chromium's call is over, when the request is open.
pub fn show_requested_toast(
    state: &Rc<State>,
    mt: MainThread,
    request: &PopoverRequest,
) -> PopoverAnswer {
    let state = Rc::downgrade(state);
    let browser = request.browser.clone();
    mt.later(move |_| {
        let Some(state) = state.upgrade() else { return };
        if let Some(window) = state.windows.of(&browser)
            && window.is_front(&browser)
        {
            send_toast(&state, &window, &browser);
        }
    });
    PopoverAnswer::App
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

fn open(browser: &Browser) -> Option<Popover> {
    browser.open_popover(PopoverKind::Toast)
}

fn toast(app: &State, browser: &Browser) -> Option<Toast> {
    let popover = open(browser)?;
    let state = popover.toast_state().ok()?;
    let text = popover.ui_text(UIText::Title);
    Some(Toast {
        id: popover.id(),
        name: popover.toast_name(),
        button: state
            .has_button
            .then(|| popover.ui_text(UIText::Accept))
            .filter(|label| !label.is_empty()),
        icon: popover
            .toast_icon_png(16, 2.0)
            .map(|png| app.pages.icons.id(png)),
        busy: state.has_throbber,
        text,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn own_toast_names_and_toast_json_shape() {
        assert_eq!(OwnToast::UrlCopied.name(), "UrlCopied");
        assert_eq!(OwnToast::Zoom(125).name(), "Zoom");
        assert_eq!(OwnToast::UpToDate.name(), "UpToDate");
        assert_eq!(OwnToast::UpdateCheckFailed.name(), "UpdateCheckFailed");
        assert!(!OwnToast::Zoom(125).text().is_empty());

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
