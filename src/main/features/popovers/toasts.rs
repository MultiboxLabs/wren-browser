// Toasts: Chromium's ("Link copied") and the app's own (Copy URL's, the zoom
// level's), which come through the Browser's toast queue alike. The app
// answers their requests with its own (`App::popover`), which the page draws
// (ipc/toast.rs, features/window/toast.tsx); Chromium still decides when each
// goes.

use std::rc::Rc;

use wren::{
    Browser, Error, MainThread, Popover, PopoverAnswer, PopoverKind, PopoverRequest, ToastOptions,
};

use crate::app::{State, strings};
use crate::ipc;

/// The app's own toasts.
#[derive(Clone, Copy)]
pub enum OwnToast {
    UrlCopied,
    /// The Duplicate Tab command made its copy, which opens behind the tab.
    TabDuplicated,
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
            OwnToast::TabDuplicated => strings::toasts::own::TAB_DUPLICATED.into(),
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
            OwnToast::TabDuplicated => "TabDuplicated",
            OwnToast::Zoom(_) => "Zoom",
            OwnToast::UpToDate => "UpToDate",
            OwnToast::UpdateCheckFailed => "UpdateCheckFailed",
        }
    }
}

/// Shows one of the app's toasts, as Chromium shows its own.
pub fn show(browser: &Browser, toast: OwnToast) -> Result<(), Error> {
    let text = toast.text();
    browser.show_toast(&ToastOptions {
        text: &text,
        name: Some(toast.name()),
        ..Default::default()
    })
}

/// Chromium's zoom bubble, for `App::popover`: the zoom is a toast of the
/// app's instead ("110%"), one for each change, through the Browser's toast
/// queue as the rest, once Chromium's call is over. Chromium's bubble does
/// not show.
pub fn show_zoom(mt: MainThread, request: &PopoverRequest) -> PopoverAnswer {
    let browser = request.browser.clone();
    mt.later(move |_| {
        if let Ok(zoom) = browser.zoom_info() {
            let _ = show(&browser, OwnToast::Zoom(zoom.percent));
        }
    });
    PopoverAnswer::None
}

/// A toast Chromium asks to show, its own or the app's, for `App::popover`:
/// the page draws it, at the window's top right, and hears of it once
/// Chromium's call is over, when the request is open.
pub fn show_requested(
    state: &Rc<State>,
    mt: MainThread,
    request: &PopoverRequest,
) -> PopoverAnswer {
    super::once_open(
        state,
        mt,
        &request.browser,
        request.popover,
        true,
        ipc::send_toast,
    );
    PopoverAnswer::App
}

/// The toast showing in `browser`, if one is.
pub fn showing(browser: &Browser) -> Option<Popover> {
    browser.open_popover(PopoverKind::Toast)
}

/// The toast showing in `browser`, if it is still the one with `id`.
pub fn named(browser: &Browser, id: &str) -> Result<Popover, String> {
    let id: u64 = id.parse().map_err(|_| "The toast has gone.")?;
    showing(browser)
        .filter(|popover| popover.id() == id)
        .ok_or_else(|| "The toast has gone.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_toasts_have_names_the_page_knows() {
        assert_eq!(OwnToast::UrlCopied.name(), "UrlCopied");
        assert_eq!(OwnToast::TabDuplicated.name(), "TabDuplicated");
        assert_eq!(OwnToast::Zoom(125).name(), "Zoom");
        assert_eq!(OwnToast::UpToDate.name(), "UpToDate");
        assert_eq!(OwnToast::UpdateCheckFailed.name(), "UpdateCheckFailed");
        assert!(!OwnToast::Zoom(125).text().is_empty());
    }
}
