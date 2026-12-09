// A link Shift-clicked in a tab's page, which Chromium would open in a new
// window, opens in a peek in front of the tab instead, in the tab's own
// Browser. Wren answers before Chromium makes the tab (`answer`), and keeps
// the request until the tab comes, which settle.rs then makes a peek
// (`take_asked`). A peek can't have one, so in a peek the link opens in a tab
// of the list. A Mini Wren, which has one page, opens it in a window as
// Chromium would.

use wren::{BrowserTab, OpenTabAnswer, OpenTabRequest, TabOpenedAs};

use super::{Peeks, can_have_peek};
use crate::app::State;

/// Where a page's new tab or window opens: a Shift-click's in the tab's own
/// Browser, as a peek where it can be one; the rest as Chromium would. Runs
/// inside Chromium's call, so it only answers.
pub fn answer(state: &State, request: &OpenTabRequest) -> OpenTabAnswer {
    let tab = request.tab;
    let shift_click = request.opened_as == TabOpenedAs::Window
        && request.user_gesture
        && !request.from_context_menu;
    let Some(browser) = tab.browser().filter(|_| shift_click) else {
        return OpenTabAnswer::AsChromium;
    };
    if !state
        .windows
        .of(&browser)
        .is_some_and(|window| !window.is_mini_wren())
    {
        return OpenTabAnswer::AsChromium;
    }
    if can_have_peek(tab) {
        state.peeks.asked.borrow_mut().insert(request.id, tab);
    }
    OpenTabAnswer::InBrowser {
        browser,
        index: None,
        active: true,
    }
}

/// The tab that new tab `tab` was asked to be a peek in front of, by a
/// Shift-click there, if it was. Each is answered once.
pub(super) fn take_asked(peeks: &Peeks, tab: BrowserTab) -> Option<BrowserTab> {
    let request = tab.state().ok()?.opened_for_request?;
    peeks.asked.borrow_mut().remove(&request)
}

/// Forgets the Shift-clicks of tabs that have closed since.
pub(super) fn forget_closed(peeks: &Peeks) {
    peeks
        .asked
        .borrow_mut()
        .retain(|_, behind| behind.browser().is_some());
}
