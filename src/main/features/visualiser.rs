// The Browser Visualiser: a window of its own showing wren://visualiser, a
// live tree of every window, the Browsers in it and their tabs, for working
// on the app. A development build's DEVELOPMENT menu opens it. What it shows
// is read in ipc/visualiser.rs, and nothing here or there changes any of it.

use std::cell::RefCell;
use std::rc::Rc;

use wren::MainThread;

use crate::app::State;
use crate::ipc;
use crate::pages::VISUALISER;
use crate::platform::{Backdrop, PageWindow, WindowKind, WindowSize};

/// The visualiser's window, while it is open.
#[derive(Default)]
pub struct Visualiser(RefCell<Option<Rc<PageWindow>>>);

const SIZE: WindowSize = WindowSize::Resizable {
    size: (1040.0, 700.0),
    min: (680.0, 400.0),
    fixed_width: false,
};

/// The visualiser's window, while it is open and not closing.
pub fn window(state: &State) -> Option<Rc<PageWindow>> {
    state.visualiser.0.borrow().clone()
}

/// Brings the visualiser forward, or opens it, to show itself once its page
/// has drawn.
pub fn show(state: &Rc<State>, mt: MainThread) {
    if let Some(page) = window(state) {
        return page.bring_forward();
    }
    let Some(profile) = state.ui_profile.borrow().clone() else {
        return;
    };
    let Some(web_view) = VISUALISER.web_view(&profile) else {
        return eprintln!("Wren could not make the visualiser's page.");
    };
    let weak = Rc::downgrade(state);
    let page = Rc::new(PageWindow::open(
        web_view,
        "Browser Visualiser",
        SIZE,
        WindowKind::Window,
        // Forgotten at once, so it can be opened again, but dropped, which
        // closes it, only when the platform's call is over.
        move || {
            let closed = weak
                .upgrade()
                .and_then(|state| state.visualiser.0.borrow_mut().take());
            mt.later(move |_| drop(closed));
            false
        },
    ));
    page.set_backdrop(Backdrop::Sidebar);
    ipc::handle_visualiser(&page, state, mt);
    ipc::watch_page_active(&page, mt);
    *state.visualiser.0.borrow_mut() = Some(page);
}
