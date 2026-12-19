// Minimised, maximised, and normal window state transitions on Windows.
// Defers ShowWindow calls while a window is still hidden before its first
// `show()`, so restoring a maximised SavedFrame never flashes before React
// paints.

use windows::Win32::UI::WindowsAndMessaging::{
    IsIconic, SW_MAXIMIZE, SW_MINIMIZE, SW_RESTORE, ShowWindow,
};
use wren::WindowState;

use super::{PageWindow, is_zoomed, state};

impl PageWindow {
    pub fn set_state(&self, window_state: WindowState) {
        let Some(state) = state(self.hwnd) else {
            return;
        };
        let shown = state.shown.get();
        match window_state {
            WindowState::Minimized => {
                if !shown {
                    state.pending_minimize.set(true);
                    state.pending_maximize.set(false);
                } else {
                    let _ = unsafe { ShowWindow(self.hwnd, SW_MINIMIZE) };
                }
            }
            WindowState::Zoomed => {
                if self.is_full_screen() {
                    return;
                }
                if !shown {
                    state.pending_maximize.set(true);
                    state.pending_minimize.set(false);
                } else {
                    if unsafe { IsIconic(self.hwnd) }.as_bool() {
                        let _ = unsafe { ShowWindow(self.hwnd, SW_RESTORE) };
                    }
                    if !is_zoomed(self.hwnd) {
                        let _ = unsafe { ShowWindow(self.hwnd, SW_MAXIMIZE) };
                    }
                }
            }
            WindowState::Normal => {
                state.pending_maximize.set(false);
                state.pending_minimize.set(false);
                if self.is_full_screen() {
                    self.set_full_screen(false);
                } else if shown
                    && (unsafe { IsIconic(self.hwnd) }.as_bool() || is_zoomed(self.hwnd))
                {
                    let _ = unsafe { ShowWindow(self.hwnd, SW_RESTORE) };
                }
            }
        }
    }
}
