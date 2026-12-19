// Chromium's undocked DevTools window on Windows: a plain WS_OVERLAPPEDWINDOW
// hosting the DevTools tab's child HWND inside a content child window.

use std::cell::Cell;
use std::ffi::c_void;
use std::sync::Once;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, GetDpiForSystem, MDT_EFFECTIVE_DPI};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetFocus, SetFocus};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, w};
use wren::{Browser, NativeView};

use super::{children, client_rect, detach, executable_icon, fill, follow_size, instance};

const DEVTOOLS_CLASS: PCWSTR = w!("WrenBrowserDevTools");
const DEVTOOLS_CONTENT_CLASS: PCWSTR = w!("WrenBrowserDevToolsContent");

struct DevToolsState {
    browser: Browser,
    content: Cell<HWND>,
    focus: Cell<HWND>,
}

fn register_devtools_classes() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let cursor = unsafe { LoadCursorW(None, IDC_ARROW) }.unwrap_or_default();
        let icon = executable_icon(SM_CXICON);
        let small_icon = executable_icon(SM_CXSMICON);
        for (name, proc_fn) in [
            (
                DEVTOOLS_CLASS,
                devtools_procedure
                    as unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT,
            ),
            (DEVTOOLS_CONTENT_CLASS, devtools_content_procedure),
        ] {
            let class = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(proc_fn),
                hInstance: instance(),
                hIcon: icon,
                hIconSm: small_icon,
                hCursor: cursor,
                lpszClassName: name,
                ..Default::default()
            };
            unsafe { RegisterClassExW(&class) };
        }
    });
}

fn devtools_state(hwnd: HWND) -> Option<&'static DevToolsState> {
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *const DevToolsState;
    unsafe { ptr.as_ref() }
}

unsafe extern "system" fn devtools_procedure(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_NCCREATE {
        let create = unsafe { &*(lparam.0 as *const CREATESTRUCTW) };
        unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, create.lpCreateParams as isize) };
    }
    let Some(state) = devtools_state(hwnd) else {
        return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) };
    };
    match message {
        WM_SIZE => {
            let content = state.content.get();
            if !content.is_invalid() {
                let client = client_rect(hwnd);
                unsafe {
                    let _ = MoveWindow(content, 0, 0, client.right, client.bottom, true);
                }
            }
        }
        WM_ACTIVATE => {
            let focus = unsafe { GetFocus() };
            let inside = |window: HWND| unsafe {
                !window.is_invalid()
                    && IsWindow(Some(window)).as_bool()
                    && IsChild(hwnd, window).as_bool()
            };
            if (wparam.0 & 0xffff) as u32 == WA_INACTIVE {
                if inside(focus) {
                    state.focus.set(focus);
                }
            } else if !inside(unsafe { GetFocus() }) && inside(state.focus.get()) {
                let _ = unsafe { SetFocus(Some(state.focus.get())) };
            }
            return LRESULT(0);
        }
        WM_CLOSE => {
            state.browser.close(|_| {});
            return LRESULT(0);
        }
        WM_ERASEBKGND => return LRESULT(1),
        WM_NCDESTROY => {
            unsafe {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                drop(Box::from_raw(
                    state as *const DevToolsState as *mut DevToolsState,
                ));
            }
            return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) };
        }
        _ => {}
    }
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}

unsafe extern "system" fn devtools_content_procedure(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_SIZE => {
            for view in children(hwnd) {
                follow_size(hwnd, view);
            }
        }
        WM_ERASEBKGND => return LRESULT(1),
        _ => {}
    }
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}

pub struct DevToolsWindow {
    browser: Browser,
    hwnd: HWND,
    content: HWND,
}

impl DevToolsWindow {
    pub fn new(browser: Browser) -> Self {
        register_devtools_classes();
        let mut pt = POINT::default();
        let _ = unsafe { GetCursorPos(&mut pt) };
        let monitor = unsafe { MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST) };
        let mut dpi_x = 0u32;
        let mut dpi_y = 0u32;
        let dpi = if unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) }
            .is_ok()
            && dpi_x > 0
        {
            dpi_x
        } else {
            unsafe { GetDpiForSystem() }.max(96)
        };
        let scale = f64::from(dpi) / 96.0;
        let (width, height) = browser.requested_bounds().map_or(
            (
                (800.0 * scale).round() as i32,
                (600.0 * scale).round() as i32,
            ),
            |bounds| (bounds.width.round() as i32, bounds.height.round() as i32),
        );
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let _ = unsafe { GetMonitorInfoW(monitor, &mut info) };
        let work = info.rcWork;
        let x = work.left + (work.right - work.left - width) / 2;
        let y = work.top + ((work.bottom - work.top - height) / 2).max(0);

        let raw_state = Box::into_raw(Box::new(DevToolsState {
            browser: browser.clone(),
            content: Cell::new(HWND::default()),
            focus: Cell::new(HWND::default()),
        }));
        let hwnd = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                DEVTOOLS_CLASS,
                w!("DevTools"),
                WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
                x,
                y,
                width,
                height,
                None,
                None,
                Some(instance()),
                Some(raw_state as *const c_void),
            )
        }
        .expect("Windows creates the DevTools window");

        let client = client_rect(hwnd);
        let content = unsafe {
            CreateWindowExW(
                WS_EX_CONTROLPARENT,
                DEVTOOLS_CONTENT_CLASS,
                w!(""),
                WS_CHILD | WS_VISIBLE | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
                0,
                0,
                client.right,
                client.bottom,
                Some(hwnd),
                None,
                Some(instance()),
                None,
            )
        }
        .unwrap_or_default();

        if let Some(state) = devtools_state(hwnd) {
            state.content.set(content);
        }

        browser.attach_to_view(unsafe { NativeView::from_raw(content.0) });
        let window = Self {
            browser,
            hwnd,
            content,
        };
        window.show_active_tab();
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = SetForegroundWindow(hwnd);
        }
        window
    }

    pub fn show_active_tab(&self) {
        let Some(tab) = self.browser.active_tab() else {
            return;
        };
        let Some(view) = tab.view() else {
            return;
        };
        let view = HWND(view.as_ptr());
        for other in children(self.content) {
            if other != view {
                detach(other);
            }
        }
        if unsafe { GetParent(view) }.ok() != Some(self.content) {
            fill(self.content, view);
            let _ = tab.focus();
        }
        let title = tab.title();
        if !title.is_empty() {
            let _ = unsafe { SetWindowTextW(self.hwnd, &HSTRING::from(title.as_str())) };
        }
    }
}

impl Drop for DevToolsWindow {
    fn drop(&mut self) {
        self.browser.attach_to_view(None);
        if unsafe { IsWindow(Some(self.hwnd)) }.as_bool() {
            if !self.content.is_invalid() {
                for view in children(self.content) {
                    detach(view);
                }
            }
            let _ = unsafe { DestroyWindow(self.hwnd) };
        }
    }
}
