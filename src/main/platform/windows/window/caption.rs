// Frameless caption hit-testing over a page's WebView on Windows:
// - TOP_EDGE: top resize border (HTTOP / HTTOPLEFT / HTTOPRIGHT), hidden when
//   maximised, in full screen, or for fixed-size windows;
// - MAXIMISE: Windows 11 Snap Layouts overlay (HTMAXBUTTON) positioned over
//   React's maximise/restore button, reporting hover back to the page.
//
// Chromium's child WebView intercepts hit-testing and only answers HTCAPTION
// for CSS app-region drag areas, so without these transparent layered child
// HWNDs neither the top resize edge nor Snap Layouts would be reachable.

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    TME_LEAVE, TME_NONCLIENT, TRACKMOUSEEVENT, TrackMouseEvent,
};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

use super::{State, client_rect, is_zoomed, scale_of, state};
use crate::platform::WindowSize;

pub(super) const CAPTION_CLASS: PCWSTR = w!("WrenBrowserCaption");

// Overlay roles stored in GWLP_USERDATA.
pub(super) const TOP_EDGE: isize = 1;
pub(super) const MAXIMISE: isize = 2;

// Horizontal thickness of the standard resize border Windows uses (and the
// amount a maximised window extends beyond the monitor edge horizontally).
pub(super) fn resize_border_x(hwnd: HWND) -> i32 {
    let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);
    unsafe {
        GetSystemMetricsForDpi(SM_CXSIZEFRAME, dpi) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi)
    }
}

// Vertical thickness of the standard resize border Windows uses (and the
// amount a maximised window extends beyond the monitor edge vertically).
pub(super) fn resize_border_y(hwnd: HWND) -> i32 {
    let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);
    unsafe {
        GetSystemMetricsForDpi(SM_CYSIZEFRAME, dpi) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi)
    }
}

pub(super) fn fixed_border_x(hwnd: HWND) -> i32 {
    let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);
    unsafe { GetSystemMetricsForDpi(SM_CXFIXEDFRAME, dpi) }
}

pub(super) fn fixed_border_y(hwnd: HWND) -> i32 {
    let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);
    unsafe { GetSystemMetricsForDpi(SM_CYFIXEDFRAME, dpi) }
}

pub(super) fn toggle_maximized(hwnd: HWND) {
    let command = if is_zoomed(hwnd) {
        SW_RESTORE
    } else {
        SW_MAXIMIZE
    };
    let _ = unsafe { ShowWindow(hwnd, command) };
}

fn set_maximize_hovered(state: &State, hovered: bool) {
    if state.maximise_hovered.replace(hovered) != hovered {
        let callbacks = state.on_maximize_hovered.borrow().clone();
        for callback in callbacks {
            callback(hovered);
        }
    }
}

// Shows the native Win32 system menu (Restore, Move, Size, Minimise, Maximise,
// Close) at client logical DIP coordinates `(x, y)`.
pub(super) fn show_system_menu(hwnd: HWND, state: &State, x: f64, y: f64) {
    let menu = unsafe { GetSystemMenu(hwnd, false) };
    if menu.is_invalid() {
        return;
    }
    let maximized = is_zoomed(hwnd);
    let resizable = matches!(
        state.size_kind,
        WindowSize::Resizable {
            fixed_width: false,
            ..
        }
    );
    let can_size = !matches!(state.size_kind, WindowSize::Fixed(_));
    let flag = |enabled: bool| if enabled { MF_ENABLED } else { MF_GRAYED };
    unsafe {
        let _ = EnableMenuItem(menu, SC_RESTORE, MF_BYCOMMAND | flag(maximized));
        let _ = EnableMenuItem(menu, SC_MOVE, MF_BYCOMMAND | flag(!maximized));
        let _ = EnableMenuItem(menu, SC_SIZE, MF_BYCOMMAND | flag(!maximized && can_size));
        let _ = EnableMenuItem(menu, SC_MINIMIZE, MF_BYCOMMAND | MF_ENABLED);
        let _ = EnableMenuItem(
            menu,
            SC_MAXIMIZE,
            MF_BYCOMMAND | flag(!maximized && resizable),
        );
        let _ = EnableMenuItem(menu, SC_CLOSE, MF_BYCOMMAND | MF_ENABLED);
    }
    let scale = scale_of(hwnd);
    let mut pt = POINT {
        x: (x * scale).round() as i32,
        y: (y * scale).round() as i32,
    };
    let _ = unsafe { ClientToScreen(hwnd, &mut pt) };
    let cmd = unsafe {
        TrackPopupMenu(
            menu,
            TPM_RIGHTBUTTON | TPM_RETURNCMD,
            pt.x,
            pt.y,
            None,
            hwnd,
            None,
        )
    };
    if cmd.0 != 0 {
        let _ =
            unsafe { PostMessageW(Some(hwnd), WM_SYSCOMMAND, WPARAM(cmd.0 as usize), LPARAM(0)) };
    }
}

// Sizes the content child window and positions the maximise and top
// resize-edge overlays. `top_edge` is placed after `maximise` so the window
// still resizes from the very top of the maximise button.
pub(super) fn arrange(hwnd: HWND, state: &State) {
    let client = client_rect(hwnd);
    let content = state.content.get();
    if !content.is_invalid() {
        unsafe {
            let _ = MoveWindow(content, 0, 0, client.right, client.bottom, true);
        }
    }
    let full_screen = state.full_screen.get().is_some();
    let maximise = state.maximise.get();
    if !maximise.is_invalid() {
        let area = state.maximise_area.get();
        let show_max = !full_screen
            && matches!(
                state.size_kind,
                WindowSize::Resizable {
                    fixed_width: false,
                    ..
                }
            )
            && area.right > area.left
            && area.bottom > area.top;
        unsafe {
            if show_max {
                let _ = SetWindowPos(
                    maximise,
                    Some(HWND_TOP),
                    area.left,
                    area.top,
                    area.right - area.left,
                    area.bottom - area.top,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            } else {
                let _ = ShowWindow(maximise, SW_HIDE);
            }
        }
        if !show_max {
            state.maximise_pressed.set(false);
            set_maximize_hovered(state, false);
        }
    }
    let top_edge = state.top_edge.get();
    if !top_edge.is_invalid() {
        let show_top =
            !full_screen && !is_zoomed(hwnd) && !matches!(state.size_kind, WindowSize::Fixed(_));
        unsafe {
            if show_top {
                let _ = SetWindowPos(
                    top_edge,
                    Some(HWND_TOP),
                    0,
                    0,
                    client.right,
                    resize_border_y(hwnd),
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
            } else {
                let _ = ShowWindow(top_edge, SW_HIDE);
            }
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
    let hit = (wparam.0 & 0xffff) as u32;
    match message {
        WM_NCHITTEST if role == MAXIMISE => return LRESULT(HTMAXBUTTON as isize),
        WM_NCHITTEST if role == TOP_EDGE => {
            if matches!(
                state.size_kind,
                WindowSize::Resizable {
                    fixed_width: true,
                    ..
                }
            ) {
                return LRESULT(HTTOP as isize);
            }
            let x = (lparam.0 & 0xffff) as i16 as i32;
            let mut rect = RECT::default();
            let _ = unsafe { GetWindowRect(hwnd, &mut rect) };
            let corner = 2 * resize_border_y(top);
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
            if role == MAXIMISE && hit == HTMAXBUTTON {
                state.maximise_pressed.set(true);
            } else {
                unsafe { SendMessageW(top, message, Some(wparam), Some(lparam)) };
            }
            return LRESULT(0);
        }
        WM_NCLBUTTONUP if role == MAXIMISE && hit == HTMAXBUTTON => {
            if state.maximise_pressed.replace(false) {
                toggle_maximized(top);
            }
            return LRESULT(0);
        }
        WM_NCMOUSEMOVE if role == MAXIMISE && hit == HTMAXBUTTON => {
            if !state.maximise_hovered.get() {
                let mut tracking = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE | TME_NONCLIENT,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                let _ = unsafe { TrackMouseEvent(&mut tracking) };
                set_maximize_hovered(&state, true);
            }
        }
        WM_NCMOUSELEAVE if role == MAXIMISE => {
            state.maximise_pressed.set(false);
            set_maximize_hovered(&state, false);
        }
        _ => {}
    }
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}
