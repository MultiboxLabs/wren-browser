// The Settings window: a window of its own showing wren://settings, where the
// user changes their settings (mod.rs does what follows a change). There is
// one at most, which Settings… and the Library's Settings button open, or
// bring forward once it is open. Its page's calls are ipc/settings.rs's.

use std::cell::Cell;
use std::rc::Rc;

use wren::MainThread;

use super::SettingsWindow;
use crate::app::{State, strings};
use crate::features::analytics;
use crate::features::shortcuts;
use crate::ipc;
use crate::pages::SETTINGS;
use crate::platform::{self, Backdrop, PageWindow, WindowKind};

/// The Settings window, while it is open and not closing.
pub fn current(state: &State) -> Option<Rc<PageWindow>> {
    state
        .settings
        .window
        .borrow()
        .as_ref()
        .filter(|slot| !slot.closing.get())
        .map(|slot| slot.page.clone())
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
    let closing = Rc::new(Cell::new(false));
    let closing_flag = closing.clone();
    let page = Rc::new(PageWindow::open(
        web_view,
        // The Dock's menu and Mission Control list the window by it.
        strings::settings::window::TITLE,
        // Room for the sidebar and a pane's rows beside it.
        platform::SETTINGS_WINDOW_SIZE,
        WindowKind::Window,
        // It goes once the platform's call is over, not inside it, as
        // dropping it closes it.
        move || {
            if closing_flag.replace(true) {
                return false;
            }
            let weak = weak.clone();
            let flag = closing_flag.clone();
            mt.later(move |_| {
                if let Some(state) = weak.upgrade() {
                    let closed = {
                        let mut slot = state.settings.window.borrow_mut();
                        slot.take_if(|current| Rc::ptr_eq(&current.closing, &flag))
                    };
                    // Drop the `PageWindow` outside the `RefCell` borrow so OS
                    // close/activation callbacks can safely read `current()`.
                    drop(closed);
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
    let weak = Rc::downgrade(&page);
    page.watch_active(mt, move |active| {
        if let Some(page) = weak.upgrade() {
            page.set_active(active);
            ipc::show_active(&page, active);
        }
    });
    // Its switches and selection are in the accent colour, as the
    // platform's controls are.
    let weak = Rc::downgrade(&page);
    page.watch_accent_colour(move || {
        if let Some(page) = weak.upgrade() {
            ipc::send_accent_colour(&page);
        }
    });
    let weak = Rc::downgrade(state);
    page.watch_page_gone(move || {
        if let Some(state) = weak.upgrade() {
            // A reload or crash ends any in-progress shortcut recording.
            shortcuts::set_recording(&state, mt, false);
        }
    });
    analytics::watch_page_crashes(state, &page);
    let previous = state
        .settings
        .window
        .borrow_mut()
        .replace(SettingsWindow { page, closing });
    drop(previous);
}
