// Borderless full screen on Windows: strips caption and resize borders and
// covers the monitor's full bounds (rcMonitor), saving style and placement to
// restore cleanly on exit.

use std::rc::Rc;

use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DWM_WINDOW_CORNER_PREFERENCE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DEFAULT,
    DWMWCP_DONOTROUND, DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONEAREST, MonitorFromWindow};
use windows::Win32::UI::WindowsAndMessaging::*;

use super::caption::arrange;
use super::frame::monitor_info;
use super::{PageWindow, is_zoomed, state};

#[derive(Clone, Copy)]
pub(super) struct FullScreenRestore {
    placement: WINDOWPLACEMENT,
    style: i32,
    ex_style: i32,
}

fn set_corner_preference(
    hwnd: windows::Win32::Foundation::HWND,
    pref: DWM_WINDOW_CORNER_PREFERENCE,
) {
    let _ = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&pref as *const DWM_WINDOW_CORNER_PREFERENCE).cast(),
            size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
        )
    };
}

impl PageWindow {
    pub fn is_full_screen(&self) -> bool {
        state(self.hwnd).is_some_and(|state| state.full_screen.get().is_some())
    }

    pub fn watch_full_screen(&self, changed: impl Fn(bool) + 'static) {
        if let Some(state) = state(self.hwnd) {
            state.on_full_screen.borrow_mut().push(Rc::new(changed));
        }
    }

    pub fn watch_full_screen_finished(&self, changed: impl Fn(bool) + 'static) {
        if let Some(state) = state(self.hwnd) {
            state
                .on_full_screen_finished
                .borrow_mut()
                .push(Rc::new(changed));
        }
    }

    pub fn allow_full_screen(&self, allowed: bool) {
        if let Some(state) = state(self.hwnd) {
            state.full_screen_allowed.set(allowed);
        }
    }

    pub fn set_full_screen(&self, full_screen: bool) {
        let Some(state) = state(self.hwnd) else {
            return;
        };
        if full_screen && !state.full_screen_allowed.get() {
            return;
        }
        if state.full_screen.get().is_some() == full_screen {
            return;
        }
        let hwnd = self.hwnd;
        // Update `state.full_screen` before notifying watchers so
        // `is_full_screen()` already reflects the target state inside
        // `watch_full_screen` callbacks (matching macOS).
        let restore = if full_screen {
            let mut placement = WINDOWPLACEMENT {
                length: size_of::<WINDOWPLACEMENT>() as u32,
                ..Default::default()
            };
            let _ = unsafe { GetWindowPlacement(hwnd, &mut placement) };
            let style = unsafe { GetWindowLongW(hwnd, GWL_STYLE) };
            let ex_style = unsafe { GetWindowLongW(hwnd, GWL_EXSTYLE) };
            state.full_screen.set(Some(FullScreenRestore {
                placement,
                style,
                ex_style,
            }));
            None
        } else {
            state.full_screen.take()
        };
        let callbacks = state.on_full_screen.borrow().clone();
        for callback in callbacks {
            callback(full_screen);
        }
        unsafe {
            if let Some(restore) = restore {
                SetWindowLongW(hwnd, GWL_STYLE, restore.style);
                SetWindowLongW(hwnd, GWL_EXSTYLE, restore.ex_style);
                set_corner_preference(hwnd, DWMWCP_DEFAULT);
                let _ = SetWindowPlacement(hwnd, &restore.placement);
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                );
            } else if let Some(saved) = state.full_screen.get() {
                if is_zoomed(hwnd) {
                    SendMessageW(
                        hwnd,
                        WM_SYSCOMMAND,
                        Some(WPARAM(SC_RESTORE as usize)),
                        Some(LPARAM(0)),
                    );
                }
                SetWindowLongW(
                    hwnd,
                    GWL_STYLE,
                    saved.style & !((WS_CAPTION | WS_THICKFRAME | WS_MAXIMIZE).0 as i32),
                );
                SetWindowLongW(
                    hwnd,
                    GWL_EXSTYLE,
                    saved.ex_style
                        & !((WS_EX_DLGMODALFRAME
                            | WS_EX_WINDOWEDGE
                            | WS_EX_CLIENTEDGE
                            | WS_EX_STATICEDGE)
                            .0 as i32),
                );
                set_corner_preference(hwnd, DWMWCP_DONOTROUND);
                let display =
                    monitor_info(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST)).rcMonitor;
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    display.left,
                    display.top,
                    display.right - display.left,
                    display.bottom - display.top,
                    SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                );
            }
        }
        arrange(hwnd, &state);
        let finished = state.on_full_screen_finished.borrow().clone();
        for callback in finished {
            callback(full_screen);
        }
    }
}
