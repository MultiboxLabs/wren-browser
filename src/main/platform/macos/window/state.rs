// A page's window minimised into the Dock, zoomed to fill its screen as its
// zoom button does, or neither. A zoomed window is macOS's maximised one.

use std::cell::Cell;
use std::rc::Rc;

use objc2_app_kit::{
    NSWindow, NSWindowDidEnterFullScreenNotification, NSWindowDidExitFullScreenNotification,
    NSWindowDidMoveNotification, NSWindowDidResizeNotification, NSWindowStyleMask,
};
use wren::WindowState;

use super::full_screen::is_full_screen;
use super::{PageWindow, observe};

impl PageWindow {
    pub fn set_state(&self, state: WindowState) {
        let window = &self.window;
        match state {
            WindowState::Minimized => window.miniaturize(None),
            WindowState::Zoomed => {
                if window.isMiniaturized() {
                    window.deminiaturize(None);
                }
                // Full screen fills the screen already.
                if !self.is_full_screen() && !window.isZoomed() {
                    window.zoom(None);
                }
            }
            WindowState::Normal => {
                if window.isMiniaturized() {
                    window.deminiaturize(None);
                }
                if self.is_full_screen() {
                    self.set_full_screen(false);
                } else if window.isZoomed() {
                    window.zoom(None);
                }
            }
        }
    }

    pub fn request_close(&self) {
        self.window.performClose(None);
    }

    pub fn is_maximized(&self) -> bool {
        is_zoomed(&self.window)
    }

    // AppKit gives no notice of a zoom. A window is zoomed while its frame is
    // the one its zoom button gives it, so each resize and move asks again,
    // as does the end of a change of full screen, which is over only after
    // the window's last resize.
    pub fn watch_maximized(&self, changed: impl Fn(bool) + 'static) {
        let changed = Rc::new(changed);
        let was = Rc::new(Cell::new(is_zoomed(&self.window)));
        let mut observers = self.observers.borrow_mut();
        for name in unsafe {
            [
                NSWindowDidResizeNotification,
                NSWindowDidMoveNotification,
                NSWindowDidEnterFullScreenNotification,
                NSWindowDidExitFullScreenNotification,
            ]
        } {
            let (changed, was, window) = (changed.clone(), was.clone(), self.window.clone());
            observers.push(observe(name, &self.window, move || {
                let now = is_zoomed(&window);
                if was.replace(now) != now {
                    changed(now);
                }
            }));
        }
    }

    // Windows' alone: macOS draws the window's buttons itself.

    pub fn windows_set_maximize_button(&self, _rect: Option<(f64, f64, f64, f64)>) {}

    pub fn windows_is_maximize_hovered(&self) -> bool {
        false
    }

    pub fn windows_watch_maximize_hovered(&self, _changed: impl Fn(bool) + 'static) {}

    pub fn windows_show_system_menu(&self, _at: (f64, f64)) {}
}

// Whether `window` is at the frame its zoom button gives it. One in full
// screen fills its screen too and is not zoomed, and one that can't be
// resized has no such frame.
fn is_zoomed(window: &NSWindow) -> bool {
    window.styleMask().contains(NSWindowStyleMask::Resizable)
        && !is_full_screen(window)
        && window.isZoomed()
}
