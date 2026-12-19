// Closing a standalone non-page top-level window (such as undocked DevTools)
// via WM_CLOSE while leaving owned Chromium bubbles and dialogs alone.

use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::GetActiveWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    GW_OWNER, GWL_STYLE, GetWindow, GetWindowLongW, PostMessageW, WM_CLOSE, WS_SYSMENU,
};

use super::PageWindow;

pub fn close_other_key_window<'a>(pages: impl IntoIterator<Item = &'a PageWindow>) -> bool {
    let active = unsafe { GetActiveWindow() };
    if active.is_invalid() {
        return false;
    }
    if unsafe { GetWindow(active, GW_OWNER) }
        .ok()
        .is_some_and(|owner| !owner.is_invalid())
    {
        return false;
    }
    let style = unsafe { GetWindowLongW(active, GWL_STYLE) } as u32;
    if (style & WS_SYSMENU.0) == 0 {
        return false;
    }
    if pages.into_iter().any(|page| page.hwnd == active) {
        return false;
    }
    let _ = unsafe { PostMessageW(Some(active), WM_CLOSE, WPARAM(0), LPARAM(0)) };
    true
}
