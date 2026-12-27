// Chromium's popovers that Wren draws in a page of its own. Chromium asks as
// each opens (`App::popover`), and still decides when it goes; `answer` says
// who shows it. Its files:
//
// - toasts.rs: toasts, Chromium's and the app's own, the zoom level's among
//   them;
// - find_bar.rs: the find bar;
// - permission_prompt.rs: a site's request for permissions.
//
// The downloads bubble is the shelf's or the Library's (downloads/shelf.rs).

pub mod find_bar;
pub mod permission_prompt;
pub mod toasts;

use std::rc::Rc;

use wren::{Browser, MainThread, Popover, PopoverAnswer, PopoverKind, PopoverRequest};

use crate::app::State;
use crate::features::downloads::shelf;
use crate::features::windows::BrowserWindow;

/// Who shows a popover Chromium opens, for `App::popover`: Wren, for those it
/// draws itself, and Chromium for the rest.
pub fn answer(state: &Rc<State>, mt: MainThread, request: &PopoverRequest) -> PopoverAnswer {
    match request.kind {
        PopoverKind::Zoom => toasts::show_zoom(mt, request),
        PopoverKind::Downloads => shelf::show_for_bubble(state, mt, request),
        PopoverKind::Permission => permission_prompt::show(state, mt, request),
        PopoverKind::Toast => toasts::show_requested(state, mt, request),
        PopoverKind::Find => find_bar::show(state, mt, request),
        _ => PopoverAnswer::Chromium,
    }
}

// Calls `tell` with the window of `browser` once Chromium's call is over, when
// the request the app answered is open, if `browser` is in front there still.
// Closes `popover` if it cannot be shown (or if the window is gone when
// `close_if_background` is false, as for Find).
fn once_open(
    state: &Rc<State>,
    mt: MainThread,
    browser: &Browser,
    popover: Popover,
    close_if_background: bool,
    tell: impl FnOnce(&State, &BrowserWindow, &Browser) + 'static,
) {
    let state = Rc::downgrade(state);
    let browser = browser.clone();
    mt.later(move |_| {
        let Some(state) = state.upgrade() else {
            let _ = popover.close();
            return;
        };
        let Some(window) = state.windows.of(&browser) else {
            let _ = popover.close();
            return;
        };
        if window.is_front(&browser) {
            tell(&state, &window, &browser);
        } else if close_if_background {
            let _ = popover.close();
        }
    });
}
