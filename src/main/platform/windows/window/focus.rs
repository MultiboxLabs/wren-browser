// The keyboard between a top-level window and the Chromium views in it.
// Windows gives it to the window itself as the window is activated, and
// leaves passing it on to a view to the window's procedure.

use std::cell::Cell;

use windows::Win32::Foundation::{HWND, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetFocus, SetFocus};
use windows::Win32::UI::WindowsAndMessaging::{
    IsChild, SHOW_WINDOW_CMD, SetForegroundWindow, ShowWindow, WA_INACTIVE,
};

// The view of a window that had the keyboard last.
#[derive(Default)]
pub(super) struct LastFocus(Cell<HWND>);

impl LastFocus {
    // WM_ACTIVATE: keeps which view has the keyboard as `hwnd` goes out of
    // use, and gives it back as `hwnd` comes into use.
    pub fn activate(&self, hwnd: HWND, wparam: WPARAM) {
        if (wparam.0 & 0xffff) as u32 == WA_INACTIVE {
            self.keep(hwnd);
        } else if !contains(hwnd, unsafe { GetFocus() }) {
            self.give_back(hwnd);
        }
    }

    // WM_SETFOCUS: `hwnd` itself was given the keyboard, which goes to the
    // view that had it last; or, with none, to `view` by `focus`, unless
    // `view` has left the window, as it does before the window is destroyed.
    pub fn pass_on(&self, hwnd: HWND, view: HWND, focus: impl FnOnce()) {
        if !self.give_back(hwnd) && contains(hwnd, view) {
            focus();
        }
    }

    // Shows `hwnd` for the first time, in front. A view given the keyboard
    // while `hwnd` was hidden is given it again: showing the window sends no
    // focus message then, as Windows had already activated it.
    pub fn show(&self, hwnd: HWND, command: SHOW_WINDOW_CMD) {
        let given_early = self.keep(hwnd);
        unsafe {
            let _ = ShowWindow(hwnd, command);
            let _ = SetForegroundWindow(hwnd);
            if given_early {
                let _ = SetFocus(Some(hwnd));
            }
        }
    }

    fn keep(&self, hwnd: HWND) -> bool {
        let focus = unsafe { GetFocus() };
        let inside = contains(hwnd, focus);
        if inside {
            self.0.set(focus);
        }
        inside
    }

    fn give_back(&self, hwnd: HWND) -> bool {
        let last = self.0.get();
        contains(hwnd, last) && unsafe { SetFocus(Some(last)) }.is_ok()
    }
}

fn contains(hwnd: HWND, view: HWND) -> bool {
    !view.is_invalid() && unsafe { IsChild(hwnd, view) }.as_bool()
}
