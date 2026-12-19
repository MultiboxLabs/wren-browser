// Frameless top resize-edge overlay over a page's WebView on Windows.
//
// Chromium's child WebView intercepts hit-testing and only answers HTCAPTION
// for CSS app-region drag areas, so without this transparent layered child
// HWND the top resize edge would be unreachable. Plan 2 can add the Windows 11
// Snap Layouts HTMAXBUTTON overlay beside TOP_EDGE in this same window class.

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

use super::{State, client_rect, is_zoomed, state};
use crate::platform::WindowSize;

pub(super) const CAPTION_CLASS: PCWSTR = w!("WrenBrowserCaption");

// Overlay roles stored in GWLP_USERDATA.
pub(super) const TOP_EDGE: isize = 1;

// Thickness of the standard resize border Windows uses (and the amount a
// maximised window extends beyond the monitor edge on each side).
pub(super) fn resize_border(hwnd: HWND) -> i32 {
    let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);
    unsafe {
        GetSystemMetricsForDpi(SM_CYSIZEFRAME, dpi) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi)
    }
}

// Sizes the content child window and positions the top resize-edge overlay.
// The top edge is hidden while maximised, in full screen, or for fixed-size
// windows.
pub(super) fn arrange(hwnd: HWND, state: &State) {
    let client = client_rect(hwnd);
    let content = state.content.get();
    if !content.is_invalid() {
        unsafe {
            let _ = MoveWindow(content, 0, 0, client.right, client.bottom, true);
        }
    }
    let top_edge = state.top_edge.get();
    if top_edge.is_invalid() {
        return;
    }
    let show_top = state.full_screen.get().is_none()
        && !is_zoomed(hwnd)
        && !matches!(state.size_kind, WindowSize::Fixed(_));
    unsafe {
        if show_top {
            let _ = SetWindowPos(
                top_edge,
                Some(HWND_TOP),
                0,
                0,
                client.right,
                resize_border(hwnd),
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        } else {
            let _ = ShowWindow(top_edge, SW_HIDE);
        }
    }
}

pub(super) unsafe extern "system" fn caption_procedure(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let role = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) };
    let top = unsafe { GetParent(hwnd) }.unwrap_or_default();
    let Some(state) = state(top) else {
        return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) };
    };
    if role != TOP_EDGE {
        return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) };
    }
    match message {
        WM_NCHITTEST => {
            if matches!(state.size_kind, WindowSize::FixedWidth { .. }) {
                return LRESULT(HTTOP as isize);
            }
            let x = (lparam.0 & 0xffff) as i16 as i32;
            let mut rect = RECT::default();
            let _ = unsafe { GetWindowRect(hwnd, &mut rect) };
            let corner = 2 * resize_border(top);
            let edge = if x < rect.left + corner {
                HTTOPLEFT
            } else if x >= rect.right - corner {
                HTTOPRIGHT
            } else {
                HTTOP
            };
            return LRESULT(edge as isize);
        }
        WM_SETCURSOR => {
            let cursor = match (lparam.0 & 0xffff) as u32 {
                HTTOP => IDC_SIZENS,
                HTTOPLEFT => IDC_SIZENWSE,
                HTTOPRIGHT => IDC_SIZENESW,
                _ => IDC_ARROW,
            };
            unsafe { SetCursor(LoadCursorW(None, cursor).ok()) };
            return LRESULT(1);
        }
        WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK => {
            unsafe { SendMessageW(top, message, Some(wparam), Some(lparam)) };
            return LRESULT(0);
        }
        _ => {}
    }
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}
