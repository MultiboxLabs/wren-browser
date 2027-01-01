// Chromium's download bubble, which the shelf or the Library shows in its
// place (ipc/downloads.rs): when the shelf opens for it, and closing the
// bubble's request as the shelf goes.

use std::cell::Cell;
use std::rc::Rc;

use wren::{MainThread, Popover, PopoverAnswer, PopoverRequest, PopoverTrigger};

use crate::app::State;
use crate::features::windows::WindowId;
use crate::ipc::{self, LibraryReveal};

/// The window whose shelf shows for Chromium's download bubble, and the
/// bubble's request, which closes as the shelf goes.
#[derive(Default)]
pub(crate) struct Shelf(Cell<Option<(WindowId, Popover)>>);

/// Chromium's download bubble, for `App::popover`. Its short list, shown as
/// all downloads are done, is the shelf of the window in front, for the few
/// seconds Chrome shows it; the full list, or one download's warning, opens
/// the Library at the downloads, and Chromium shows nothing. A Mini Wren
/// has neither: the indicator is in the browser window.
pub fn show_for_bubble(
    state: &Rc<State>,
    mt: MainThread,
    request: &PopoverRequest,
) -> PopoverAnswer {
    let Some(window) = state.windows.of(&request.browser) else {
        return PopoverAnswer::None;
    };
    let automatic = request.trigger == PopoverTrigger::Automatic && request.download.is_none();
    if window.is_mini_wren() || (automatic && !window.is_front(&request.browser)) {
        return PopoverAnswer::None;
    }
    let id = window.id;
    let popover = request.popover;
    let download = request.download.map(|download| download.id().to_string());
    let state = Rc::downgrade(state);
    mt.later(move |_| {
        let Some(state) = state.upgrade() else {
            if automatic {
                let _ = popover.close();
            }
            return;
        };
        let window = state.windows.get(id);
        match window {
            Some(window) if automatic => {
                // One shelf at a time: a request it showed for before closes.
                close_request(&state);
                state.downloads.shelf.0.set(Some((id, popover)));
                ipc::send_show_shelf(&window);
            }
            Some(window) => {
                ipc::send_library_reveal(&window, Some(LibraryReveal::Downloads { download }));
            }
            // The window went in the meantime.
            None if automatic => {
                let _ = popover.close();
            }
            None => {}
        }
    });
    if automatic {
        PopoverAnswer::App
    } else {
        PopoverAnswer::None
    }
}

/// Window `id`'s shelf has gone, so the bubble's request it showed for closes.
/// Any other shelf going is no request's.
pub fn done(state: &State, id: WindowId) {
    if let Some((shown_in, _)) = state.downloads.shelf.0.get()
        && shown_in == id
    {
        close_request(state);
    }
}

// Closes the request of Chromium's bubble a shelf shows for, if one does.
fn close_request(state: &State) {
    if let Some((_, popover)) = state.downloads.shelf.0.take() {
        let _ = popover.close();
    }
}
