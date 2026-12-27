// A page's request for permissions, such as location or the camera: the app
// answers it with a prompt of its own in place of Chromium's, which the page
// draws and answers (ipc/permission.rs).

use std::rc::Rc;

use wren::{Browser, MainThread, Popover, PopoverAnswer, PopoverKind, PopoverRequest};

use crate::app::State;
use crate::ipc;

/// A page's request for permissions, for `App::popover`: the page's prompt
/// off its page info button, which the page hears of once Chromium's call
/// is over. Whether it is quiet can be read only then: Wren Runtime gives
/// out a request's data once the app has answered it as its own. Chromium's
/// prompt shows while a page has the window, which hides the button.
pub fn show(state: &Rc<State>, mt: MainThread, request: &PopoverRequest) -> PopoverAnswer {
    let Some(window) = state.windows.of(&request.browser) else {
        return PopoverAnswer::Chromium;
    };
    if window.is_full_screen_for_page() {
        return PopoverAnswer::Chromium;
    }
    super::once_open(
        state,
        mt,
        &request.browser,
        request.popover,
        true,
        |_, window, browser| {
            ipc::send_permission(window, browser);
        },
    );
    PopoverAnswer::App
}

/// The request open in `browser`, if one is.
pub fn open(browser: &Browser) -> Option<Popover> {
    browser.open_popover(PopoverKind::Permission)
}

/// The open request, if it is still the one of `id`, which the page names.
pub fn named(browser: &Browser, id: &str) -> Result<Popover, String> {
    let id: u64 = id.parse().map_err(|_| "The request has gone.")?;
    open(browser)
        .filter(|popover| popover.id() == id)
        .ok_or_else(|| "The request has gone.".into())
}
