// Find in page: Chromium finds, and the page draws the bar (ipc/find.rs,
// components/tab-view/find-bar.tsx), which the app answers its request with
// (`App::popover`). Chromium decides when a find opens, by ⌘F or by Find Next,
// and when it ends, as when its tab is switched away from; the page's field
// sets the string, steps through the matches, and closes it.

use std::rc::Rc;

use wren::{
    Browser, ChromiumCommand, Find, MainThread, PageToken, Popover, PopoverAnswer, PopoverKind,
    PopoverRequest, PopoverTrigger,
};

use crate::app::State;
use crate::features::analytics::{self, Event};
use crate::features::tabs::input;
use crate::ipc;

/// Chromium's find bar, for `App::popover`: the page draws the bar, at the
/// active tab's, and hears of it once Chromium's call is over, when the
/// request is open.
pub fn show(state: &Rc<State>, mt: MainThread, request: &PopoverRequest) -> PopoverAnswer {
    // A find the user opened takes the keyboard; one that comes back with
    // its tab does not.
    let focus = request.trigger != PopoverTrigger::Automatic;
    if focus {
        analytics::record(state, Event::FindOpened);
    }
    let tab = request.tab;
    super::once_open(
        state,
        mt,
        &request.browser,
        request.popover,
        false,
        move |_, window, browser| {
            if focus {
                let _ = window.page.web_view.focus();
            }
            ipc::send_show_find(window, browser, tab, focus);
        },
    );
    PopoverAnswer::App
}

/// Opens Chromium's find bar on `browser`'s active tab, as Edit ▸ Find (⌘F)
/// does.
pub fn open(browser: &Browser) -> Result<(), String> {
    browser
        .run_chromium_command(ChromiumCommand::Find)
        .map_err(|error| error.to_string())
}

/// Sets the active find bar's search string.
pub fn set_query(browser: &Browser, query: &str) -> Result<(), String> {
    browser
        .set_find_string(page(browser)?, query)
        .map_err(|error| error.to_string())
}

/// Steps the active find bar to the next match (`forward == true`) or
/// previous match (`forward == false`), wrapping at the ends.
pub fn step(browser: &Browser, forward: bool) -> Result<(), String> {
    let find = if forward { Find::Next } else { Find::Previous };
    browser
        .find(page(browser)?, find)
        .map_err(|error| error.to_string())
}

/// Ends the find, the current match left selected, or clicked if `activate`,
/// and gives the active tab's page the keyboard back.
pub fn end(state: &State, browser: &Browser, activate: bool) -> Result<(), String> {
    let ended = if activate {
        browser.find(page(browser)?, Find::EndActivate)
    } else {
        request(browser).ok_or("There is no find open.")?.close()
    };
    ended.map_err(|error| error.to_string())?;
    input::give_back_keyboard(state, browser);
    Ok(())
}

/// The request the app answered with its own bar, while the find is open.
pub fn request(browser: &Browser) -> Option<Popover> {
    browser.open_popover(PopoverKind::Find)
}

// The active tab's page, if it has a find open, which find actions act on.
fn page(browser: &Browser) -> Result<PageToken, String> {
    request(browser)
        .and_then(|_| browser.find_info().ok())
        .filter(|info| info.open)
        .map(|info| info.page)
        .ok_or_else(|| "There is no find open.".into())
}
