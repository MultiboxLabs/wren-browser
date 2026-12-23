// Which windows are in front of the window, for how much of it they cover
// (platform/window.rs).

use std::ffi::c_void;
use std::mem::size_of;

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{
    DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DWMWINDOWATTRIBUTE, DwmGetWindowAttribute,
};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{
    GW_HWNDPREV, GWL_EXSTYLE, GetClassNameW, GetWindow, GetWindowLongPtrW,
    GetWindowThreadProcessId, IsIconic, IsWindowVisible, WS_EX_TOPMOST, WS_EX_TRANSPARENT,
};

use super::PageWindow;
use crate::platform::window::WindowBounds;

/// The most windows it goes through: the order can change on the way, which
/// could send it round again.
const MOST: usize = 1000;

/// How the class of each of Chromium's top-level windows starts.
const CHROMIUM_CLASS: &str = "Chrome_WidgetWin_";

impl PageWindow {
    /// Where the window is, and each window in front of it. Those that stay
    /// on top of every app, such as the taskbar and Picture in Picture, are
    /// left out, and so are overlays that clicks go through and Chromium's own
    /// windows: it lays a clear one over all of this one, for its bubbles.
    pub fn windows_in_front(&self) -> Option<(WindowBounds, Vec<WindowBounds>)> {
        if !is_shown(self.hwnd) {
            return None;
        }
        let next = |hwnd: &HWND| {
            unsafe { GetWindow(*hwnd, GW_HWNDPREV) }
                .ok()
                .filter(|hwnd| !hwnd.is_invalid())
        };
        let in_front = std::iter::successors(next(&self.hwnd), next)
            .take(MOST)
            .filter(|hwnd| is_shown(*hwnd) && !floats(*hwnd) && !is_chromiums(*hwnd))
            .filter_map(bounds)
            .collect();
        Some((bounds(self.hwnd)?, in_front))
    }
}

// Whether the window is on a screen. Windows keeps the windows of another
// desktop, and of a suspended app, visible but cloaked.
fn is_shown(hwnd: HWND) -> bool {
    let shown = unsafe { IsWindowVisible(hwnd).as_bool() && !IsIconic(hwnd).as_bool() };
    shown && attribute::<u32>(hwnd, DWMWA_CLOAKED).is_none_or(|cloaked| cloaked == 0)
}

fn floats(hwnd: HWND) -> bool {
    let style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) } as u32;
    style & (WS_EX_TOPMOST.0 | WS_EX_TRANSPARENT.0) != 0
}

// Whether Chromium made the window, in this process. Nothing ties it to the
// window it is for: that is not its owner. Another app built on Chromium has
// windows of the same class, which do cover this one.
fn is_chromiums(hwnd: HWND) -> bool {
    let mut process = 0;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut process)) };
    if process != unsafe { GetCurrentProcessId() } {
        return false;
    }
    let mut class = [0; 64];
    let length = unsafe { GetClassNameW(hwnd, &mut class) }.max(0) as usize;
    String::from_utf16_lossy(&class[..length]).starts_with(CHROMIUM_CLASS)
}

// The window as it is drawn: GetWindowRect counts the unseen edges it is
// resized by.
fn bounds(hwnd: HWND) -> Option<WindowBounds> {
    let rect = attribute::<RECT>(hwnd, DWMWA_EXTENDED_FRAME_BOUNDS)?;
    Some(WindowBounds {
        left: rect.left.into(),
        top: rect.top.into(),
        right: rect.right.into(),
        bottom: rect.bottom.into(),
    })
}

fn attribute<T: Default>(hwnd: HWND, which: DWMWINDOWATTRIBUTE) -> Option<T> {
    let mut value = T::default();
    unsafe {
        DwmGetWindowAttribute(
            hwnd,
            which,
            (&raw mut value).cast::<c_void>(),
            size_of::<T>() as u32,
        )
    }
    .ok()?;
    Some(value)
}
