// The Settings window: a window of its own showing wren://settings, where the
// user changes their settings (mod.rs does what follows a change). There is
// one at most, which Settings… and the Library's Settings button open, or
// bring forward once it is open. Its page's calls are ipc/settings.rs's.

use std::rc::Rc;

use wren::MainThread;

use crate::app::{State, strings};
use crate::ipc;
use crate::pages::SETTINGS;
use crate::platform::{Backdrop, PageWindow, WindowKind, WindowSize};
use crate::shortcuts;
use crate::windows;

/// The window's content as it opens: room for the sidebar and a pane's rows
/// beside it. The user can make it taller, or shorter down to the least
/// that shows a pane's first rows, but never wider, as the platform's
/// settings windows.
const SIZE: (f64, f64) = (660.0, 560.0);
const MIN_HEIGHT: f64 = 400.0;

/// The Settings window, while it is open.
pub fn current(state: &State) -> Option<Rc<PageWindow>> {
    state.settings_window.borrow().clone()
}

/// Brings the Settings window forward, or opens it, to show itself once its
/// page has drawn.
pub fn show(state: &Rc<State>, mt: MainThread) {
    if let Some(page) = current(state) {
        return page.bring_forward();
    }
    let Some(profile) = state.ui_profile.borrow().clone() else {
        return;
    };
    let Some(web_view) = SETTINGS.web_view(&profile) else {
        eprintln!("Wren could not make the Settings window's page.");
        return;
    };
    let weak = Rc::downgrade(state);
    let page = Rc::new(PageWindow::open(
        web_view,
        // The Dock's menu and Mission Control list the window by it.
        strings::settings::window::TITLE,
        WindowSize::FixedWidth {
            size: SIZE,
            min_height: MIN_HEIGHT,
        },
        WindowKind::Window,
        // It goes once the platform's call is over, not inside it, as
        // dropping it closes it.
        move || {
            let weak = weak.clone();
            mt.later(move |_| {
                if let Some(state) = weak.upgrade() {
                    state.settings_window.take();
                    // Its page can no longer say it stopped.
                    shortcuts::set_recording(&state, mt, false);
                }
            });
            false
        },
    ));
    // A settings window is never full screen, as the platform's are not.
    page.allow_full_screen(false);
    // The page is see-through from edge to edge, its sidebar and its panes
    // alike, over a backdrop clear enough that the desktop's colours show.
    page.set_backdrop(Backdrop::Sidebar);
    ipc::handle_settings_window(&page, state, mt);
    // Its switches and selection are in the accent colour, as the
    // platform's controls are.
    let weak = Rc::downgrade(&page);
    page.watch_accent_colour(move || {
        if let Some(page) = weak.upgrade() {
            ipc::send_accent_colour(&page);
        }
    });
    windows::count_crashes(state, &page);
    *state.settings_window.borrow_mut() = Some(page);
}
