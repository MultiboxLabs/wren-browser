// Windows' side of platform/window.rs: a real WS_OVERLAPPEDWINDOW wrapping the
// page's WebView child HWND, with a custom client-drawn title bar via
// WM_NCCALCSIZE so native shadows, rounded corners, animations, and Aero Snap
// stay intact.
//
// Files:
// - caption.rs: top resize-border overlay and WM_NCCALCSIZE border helper;
// - frame.rs: sizing, DPI conversion, cascading, placement, and SavedFrame;
// - full_screen.rs: borderless monitor full screen and style/placement restore;
// - state.rs: minimised, maximised, and normal state transitions;
// - pointer.rs: cursor queries and active-only pointer watching;
// - devtools.rs: undocked Chromium DevTools window;
// - key_window.rs: closing standalone non-page top-level windows.

mod caption;
mod devtools;
mod frame;
mod full_screen;
mod key_window;
mod pointer;
mod state;

use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::rc::Rc;
use std::sync::Once;

use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DWM_SYSTEMBACKDROP_TYPE, DWM_WINDOW_CORNER_PREFERENCE, DWMSBT_MAINWINDOW, DWMSBT_TABBEDWINDOW,
    DWMSBT_TRANSIENTWINDOW, DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE,
    DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DEFAULT, DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, CreateSolidBrush, DeleteObject, EndPaint, FillRect, HDC, InvalidateRect,
    PAINTSTRUCT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetActiveWindow, GetFocus, SetFocus};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, HSTRING, PCWSTR, w};
use wren::{MainThread, WebView};

use crate::platform::{Backdrop, WindowKind, WindowSize};
use caption::{
    CAPTION_CLASS, MAXIMISE, TOP_EDGE, arrange, caption_procedure, fixed_border_x, fixed_border_y,
    resize_border_x, resize_border_y,
};
use full_screen::FullScreenRestore;
use pointer::{POINTER_TIMER_ID, PointerWatch};

pub use devtools::DevToolsWindow;
pub use key_window::close_other_key_window;

const WINDOW_CLASS: PCWSTR = w!("WrenBrowserWindow");
const CONTENT_CLASS: PCWSTR = w!("WrenBrowserContent");

// Solid fallback background colours (COLORREF is 0x00BBGGRR) used on Windows 10
// or whenever DWM system backdrop is unavailable.
const LIGHT_FALLBACK: COLORREF = COLORREF(0x00F3_F3F3);
const DARK_FALLBACK: COLORREF = COLORREF(0x0020_2020);

type WindowProcedure = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;

// All live PageWindow HWNDs on the main thread, so activation changes in any
// window (including switching away from a window with an owned Chromium bubble)
// trigger `is_active` re-checks across every open window.
thread_local! {
    static OPEN_WINDOWS: RefCell<Vec<HWND>> = const { RefCell::new(Vec::new()) };
}

pub struct PageWindow {
    pub(super) hwnd: HWND,
}

type ActiveListener = (MainThread, Rc<dyn Fn()>);
type BoolCallback = Rc<dyn Fn(bool)>;
type UnitCallback = Rc<dyn Fn()>;

// Per-window state stored in GWLP_USERDATA as an Rc<State> raw pointer from
// WM_NCCREATE until WM_NCDESTROY. Cloning the Rc during message dispatch keeps
// State alive even if a callback synchronously destroys the HWND.
struct State {
    size_kind: WindowSize,
    should_close: Rc<dyn Fn() -> bool>,
    content: Cell<HWND>,
    top_edge: Cell<HWND>,
    maximise: Cell<HWND>,
    maximise_area: Cell<RECT>,
    maximise_hovered: Cell<bool>,
    maximise_pressed: Cell<bool>,
    maximized: Cell<bool>,
    shown: Cell<bool>,
    pending_maximize: Cell<bool>,
    pending_minimize: Cell<bool>,
    full_screen: Cell<Option<FullScreenRestore>>,
    full_screen_allowed: Cell<bool>,
    focus: Cell<HWND>,
    dark: Cell<bool>,
    backdrop: Cell<Backdrop>,
    dwm_backdrop: Cell<bool>,
    active_paint: Cell<bool>,
    in_size_move: Cell<Option<(i32, i32)>>,
    on_resized: RefCell<Option<UnitCallback>>,
    on_active: RefCell<Vec<ActiveListener>>,
    on_accent_colour: RefCell<Option<UnitCallback>>,
    on_full_screen: RefCell<Vec<BoolCallback>>,
    on_full_screen_finished: RefCell<Vec<BoolCallback>>,
    on_maximized: RefCell<Vec<BoolCallback>>,
    on_maximize_hovered: RefCell<Vec<BoolCallback>>,
    pointer_watch: RefCell<Option<PointerWatch>>,
}

pub(super) fn instance() -> HINSTANCE {
    unsafe { GetModuleHandleW(None) }.unwrap_or_default().into()
}

// The bundled app icon (IDR_MAINFRAME, stamped by `wren bundle`).
pub(super) fn executable_icon(size: SYSTEM_METRICS_INDEX) -> HICON {
    let pixels = unsafe { GetSystemMetrics(size) };
    unsafe {
        LoadImageW(
            Some(instance()),
            w!("IDR_MAINFRAME"),
            IMAGE_ICON,
            pixels,
            pixels,
            LR_SHARED,
        )
    }
    .map(|icon| HICON(icon.0))
    .unwrap_or_default()
}

fn register_classes() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let cursor = unsafe { LoadCursorW(None, IDC_ARROW) }.unwrap_or_default();
        let icon = executable_icon(SM_CXICON);
        let small_icon = executable_icon(SM_CXSMICON);
        for (name, procedure) in [
            (WINDOW_CLASS, window_procedure as WindowProcedure),
            (CONTENT_CLASS, content_procedure),
            (CAPTION_CLASS, caption_procedure),
        ] {
            let class = WNDCLASSEXW {
                cbSize: size_of::<WNDCLASSEXW>() as u32,
                lpfnWndProc: Some(procedure),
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

fn state(hwnd: HWND) -> Option<Rc<State>> {
    if hwnd.is_invalid() || !unsafe { IsWindow(Some(hwnd)) }.as_bool() {
        return None;
    }
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *const State;
    if ptr.is_null() {
        return None;
    }
    unsafe {
        Rc::increment_strong_count(ptr);
        Some(Rc::from_raw(ptr))
    }
}

pub(super) fn scale_of(hwnd: HWND) -> f64 {
    f64::from(unsafe { GetDpiForWindow(hwnd) }.max(96)) / 96.0
}

pub(super) fn client_rect(hwnd: HWND) -> RECT {
    let mut rect = RECT::default();
    let _ = unsafe { GetClientRect(hwnd, &mut rect) };
    rect
}

pub(super) fn window_rect(hwnd: HWND) -> RECT {
    let mut rect = RECT::default();
    let _ = unsafe { GetWindowRect(hwnd, &mut rect) };
    rect
}

pub(super) fn is_zoomed(hwnd: HWND) -> bool {
    unsafe { IsZoomed(hwnd) }.as_bool()
}

pub(super) fn children(hwnd: HWND) -> Vec<HWND> {
    let mut list = Vec::new();
    let mut child = unsafe { GetWindow(hwnd, GW_CHILD) }.unwrap_or_default();
    while !child.is_invalid() {
        list.push(child);
        child = unsafe { GetWindow(child, GW_HWNDNEXT) }.unwrap_or_default();
    }
    list
}

// Parents `view` into `parent` and sizes it to fill `parent`'s client area.
pub(super) fn fill(parent: HWND, view: HWND) {
    let client = client_rect(parent);
    unsafe {
        let _ = SetParent(view, Some(parent));
        let _ = SetWindowPos(
            view,
            Some(HWND_TOP),
            0,
            0,
            client.right,
            client.bottom,
            SWP_NOACTIVATE,
        );
    }
}

// Resizes `view` to `parent`'s client area without re-parenting it.
pub(super) fn follow_size(parent: HWND, view: HWND) {
    let client = client_rect(parent);
    unsafe {
        let _ = SetWindowPos(
            view,
            None,
            0,
            0,
            client.right,
            client.bottom,
            SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}

// Reparents a Wren-owned child view to HWND_MESSAGE before destroying the host
// window so Runtime-owned views outlive host destruction safely.
pub(super) fn detach(view: HWND) {
    let _ = unsafe { SetParent(view, Some(HWND_MESSAGE)) };
}

fn tear_down(hwnd: HWND) {
    if hwnd.is_invalid() || !unsafe { IsWindow(Some(hwnd)) }.as_bool() {
        return;
    }
    if let Some(state) = state(hwnd) {
        pointer::stop_timer(hwnd, &state);
        let content = state.content.get();
        if !content.is_invalid() {
            for view in children(content) {
                detach(view);
            }
        }
    }
    let _ = unsafe { DestroyWindow(hwnd) };
}

// Walks GetActiveWindow() up GW_OWNER so `hwnd` stays active while an owned
// Chromium bubble or dialog is open over it.
pub(super) fn is_active(hwnd: HWND) -> bool {
    let mut current = unsafe { GetActiveWindow() };
    while !current.is_invalid() {
        if current == hwnd {
            return true;
        }
        current = unsafe { GetWindow(current, GW_OWNER) }.unwrap_or_default();
    }
    false
}

fn notify_activation_changed() {
    let windows = OPEN_WINDOWS.with(|list| list.borrow().clone());
    for hwnd in windows {
        let Some(state) = state(hwnd) else {
            continue;
        };
        let listeners: Vec<ActiveListener> = state.on_active.borrow().clone();
        for (mt, callback) in listeners {
            mt.later(move |_| callback());
        }
    }
}

fn supports_system_backdrop() -> bool {
    super::system::os_version_numbers()
        .is_some_and(|(major, _, build)| major > 10 || (major == 10 && build >= 22621))
}

fn paint_background(hwnd: HWND, hdc: HDC, state: &State) {
    if state.dwm_backdrop.get() {
        // With WS_EX_NOREDIRECTIONBITMAP on Windows 11, DWM renders Mica /
        // Mica Alt / Acrylic directly behind Chromium's DirectComposition
        // WebView without a GDI redirection bitmap or DwmExtendFrameIntoClientArea.
        return;
    }
    let rect = client_rect(hwnd);
    unsafe {
        let color = if state.dark.get() {
            DARK_FALLBACK
        } else {
            LIGHT_FALLBACK
        };
        let brush = CreateSolidBrush(color);
        let _ = FillRect(hdc, &rect, brush);
        let _ = DeleteObject(brush.into());
    }
}

fn apply_backdrop(hwnd: HWND, state: &State) {
    if !supports_system_backdrop() {
        state.dwm_backdrop.set(false);
        invalidate_surface(hwnd, state);
        return;
    }
    let kind: DWM_SYSTEMBACKDROP_TYPE = match state.backdrop.get() {
        Backdrop::Window => DWMSBT_MAINWINDOW,
        Backdrop::Panel => DWMSBT_TRANSIENTWINDOW,
        Backdrop::Sidebar => DWMSBT_TABBEDWINDOW,
    };
    let ok = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            (&kind as *const DWM_SYSTEMBACKDROP_TYPE).cast(),
            size_of::<DWM_SYSTEMBACKDROP_TYPE>() as u32,
        )
    }
    .is_ok();
    state.dwm_backdrop.set(ok);
    invalidate_surface(hwnd, state);
}

fn invalidate_surface(hwnd: HWND, state: &State) {
    unsafe {
        let _ = InvalidateRect(Some(hwnd), None, true);
        let content = state.content.get();
        if !content.is_invalid() {
            let _ = InvalidateRect(Some(content), None, true);
        }
    }
}

fn is_immersive_color_set(lparam: LPARAM) -> bool {
    let ptr = lparam.0 as *const u16;
    if ptr.is_null() {
        return false;
    }
    let mut len = 0usize;
    while len < 64 {
        if unsafe { *ptr.add(len) } == 0 {
            break;
        }
        len += 1;
    }
    let slice = unsafe { std::slice::from_raw_parts(ptr, len) };
    String::from_utf16_lossy(slice) == "ImmersiveColorSet"
}

unsafe extern "system" fn window_procedure(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_NCCREATE {
        let create = unsafe { &*(lparam.0 as *const CREATESTRUCTW) };
        unsafe { SetWindowLongPtrW(hwnd, GWLP_USERDATA, create.lpCreateParams as isize) };
    }
    let Some(state) = state(hwnd) else {
        return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) };
    };
    match message {
        // Collapse the top title bar without delegating to DefWindowProcW so
        // DWM does not paint native caption buttons into the extended frame
        // when Mica/Acrylic is active, while keeping side/bottom resize
        // borders, drop shadows, rounded corners, and Aero Snap intact.
        WM_NCCALCSIZE => {
            if state.full_screen.get().is_some() {
                return LRESULT(0);
            }
            let rect = if wparam.0 == 0 {
                unsafe { &mut *(lparam.0 as *mut RECT) }
            } else {
                unsafe { &mut (*(lparam.0 as *mut NCCALCSIZE_PARAMS)).rgrc[0] }
            };
            if is_zoomed(hwnd) {
                let bx = resize_border_x(hwnd);
                let by = resize_border_y(hwnd);
                rect.left += bx;
                rect.right -= bx;
                rect.top += by;
                rect.bottom -= by;
            } else if matches!(state.size_kind, WindowSize::Fixed(_)) {
                let bx = fixed_border_x(hwnd);
                let by = fixed_border_y(hwnd);
                rect.left += bx;
                rect.right -= bx;
                rect.bottom -= by;
            } else {
                let bx = resize_border_x(hwnd);
                let by = resize_border_y(hwnd);
                rect.left += bx;
                rect.right -= bx;
                rect.bottom -= by;
            }
            return LRESULT(0);
        }
        // Prevent DefWindowProcW from repainting legacy non-client caption
        // chrome on activation transitions while still letting Windows update
        // activation state.
        WM_NCACTIVATE => {
            if !unsafe { IsIconic(hwnd) }.as_bool() {
                return LRESULT(1);
            }
        }
        WM_SIZE => {
            arrange(hwnd, &state);
            let maximized = is_zoomed(hwnd);
            if state.maximized.replace(maximized) != maximized {
                let callbacks = state.on_maximized.borrow().clone();
                for callback in callbacks {
                    callback(maximized);
                }
            }
        }
        WM_GETMINMAXINFO => {
            let info = unsafe { &mut *(lparam.0 as *mut MINMAXINFO) };
            frame::apply_min_max_info(hwnd, &state, info);
            return LRESULT(0);
        }
        WM_ENTERSIZEMOVE => {
            let rect = window_rect(hwnd);
            state
                .in_size_move
                .set(Some((rect.right - rect.left, rect.bottom - rect.top)));
        }
        WM_EXITSIZEMOVE => {
            if let Some((old_w, old_h)) = state.in_size_move.take() {
                let rect = window_rect(hwnd);
                if (rect.right - rect.left, rect.bottom - rect.top) != (old_w, old_h)
                    && let Some(callback) = state.on_resized.borrow().clone()
                {
                    callback();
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
            notify_activation_changed();
            return LRESULT(0);
        }
        WM_ACTIVATEAPP => {
            notify_activation_changed();
        }
        WM_DPICHANGED => {
            let suggested = unsafe { &*(lparam.0 as *const RECT) };
            unsafe {
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    suggested.left,
                    suggested.top,
                    suggested.right - suggested.left,
                    suggested.bottom - suggested.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            arrange(hwnd, &state);
            return LRESULT(0);
        }
        WM_SETTINGCHANGE if is_immersive_color_set(lparam) => {
            if let Some(callback) = state.on_accent_colour.borrow().clone() {
                callback();
            }
        }
        WM_DWMCOLORIZATIONCOLORCHANGED => {
            if let Some(callback) = state.on_accent_colour.borrow().clone() {
                callback();
            }
        }
        WM_TIMER if wparam.0 == POINTER_TIMER_ID => {
            pointer::on_timer(hwnd, &state);
            return LRESULT(0);
        }
        WM_ERASEBKGND => {
            paint_background(hwnd, HDC(wparam.0 as *mut c_void), &state);
            return LRESULT(1);
        }
        WM_PAINT => {
            let mut paint = PAINTSTRUCT::default();
            let hdc = unsafe { BeginPaint(hwnd, &mut paint) };
            paint_background(hwnd, hdc, &state);
            let _ = unsafe { EndPaint(hwnd, &paint) };
            return LRESULT(0);
        }
        WM_CLOSE => {
            if (state.should_close)() {
                tear_down(hwnd);
            }
            return LRESULT(0);
        }
        WM_NCDESTROY => {
            OPEN_WINDOWS.with(|list| list.borrow_mut().retain(|&window| window != hwnd));
            let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *const State;
            if !ptr.is_null() {
                unsafe {
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                    drop(Rc::from_raw(ptr));
                }
            }
            return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) };
        }
        _ => {}
    }
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}

unsafe extern "system" fn content_procedure(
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
        WM_ERASEBKGND => {
            if let Ok(top) = unsafe { GetParent(hwnd) }
                && let Some(state) = state(top)
            {
                paint_background(hwnd, HDC(wparam.0 as *mut c_void), &state);
            }
            return LRESULT(1);
        }
        WM_PAINT => {
            let mut paint = PAINTSTRUCT::default();
            let hdc = unsafe { BeginPaint(hwnd, &mut paint) };
            if let Ok(top) = unsafe { GetParent(hwnd) }
                && let Some(state) = state(top)
            {
                paint_background(hwnd, hdc, &state);
            }
            let _ = unsafe { EndPaint(hwnd, &paint) };
            return LRESULT(0);
        }
        _ => {}
    }
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}

fn style_for(size: WindowSize) -> WINDOW_STYLE {
    match size {
        WindowSize::Resizable { .. } => WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
        WindowSize::FixedWidth { .. } => {
            WINDOW_STYLE(WS_OVERLAPPEDWINDOW.0 & !WS_MAXIMIZEBOX.0) | WS_CLIPCHILDREN
        }
        WindowSize::Fixed(_) => {
            WINDOW_STYLE(WS_OVERLAPPEDWINDOW.0 & !(WS_THICKFRAME.0 | WS_MAXIMIZEBOX.0))
                | WS_CLIPCHILDREN
        }
    }
}

fn show_hwnd(hwnd: HWND) {
    let Some(state) = state(hwnd) else {
        return;
    };
    if state.shown.replace(true) {
        return;
    }
    let command = if state.pending_minimize.replace(false) {
        SW_SHOWMINNOACTIVE
    } else if state.pending_maximize.replace(false) {
        SW_SHOWMAXIMIZED
    } else {
        SW_SHOW
    };
    unsafe {
        let _ = ShowWindow(hwnd, command);
        if command != SW_SHOWMINNOACTIVE {
            let _ = SetForegroundWindow(hwnd);
        }
    }
}

impl PageWindow {
    pub fn open(
        web_view: &Rc<WebView>,
        title: &str,
        size: WindowSize,
        _kind: WindowKind,
        should_close: impl Fn() -> bool + 'static,
    ) -> PageWindow {
        register_classes();
        // Both WindowKind::Window and WindowKind::Panel use normal top-level
        // WS_OVERLAPPEDWINDOW frames (no WS_EX_TOOLWINDOW or WS_EX_NOACTIVATE)
        // so Mini Wren stays reachable in the taskbar and Alt-Tab with native
        // shadows and rounded corners.
        let style = style_for(size);
        // On Windows 11 22H2+, WS_EX_NOREDIRECTIONBITMAP lets DWM render Mica /
        // Mica Alt / Acrylic directly behind Chromium's DirectComposition views
        // without DwmExtendFrameIntoClientArea(-1) (which causes DWM to paint
        // unclickable native ghost caption buttons behind transparent corners).
        let ex_style = if supports_system_backdrop() {
            WS_EX_NOREDIRECTIONBITMAP
        } else {
            WINDOW_EX_STYLE::default()
        };
        let initial_dips = match size {
            WindowSize::Resizable { size, .. }
            | WindowSize::FixedWidth { size, .. }
            | WindowSize::Fixed(size) => size,
        };
        let (x, y, width, height) = frame::initial_centered_rect(style, ex_style, initial_dips);

        let state_rc = Rc::new(State {
            size_kind: size,
            should_close: Rc::new(should_close),
            content: Cell::new(HWND::default()),
            top_edge: Cell::new(HWND::default()),
            maximise: Cell::new(HWND::default()),
            maximise_area: Cell::new(RECT::default()),
            maximise_hovered: Cell::new(false),
            maximise_pressed: Cell::new(false),
            maximized: Cell::new(false),
            shown: Cell::new(false),
            pending_maximize: Cell::new(false),
            pending_minimize: Cell::new(false),
            full_screen: Cell::new(None),
            full_screen_allowed: Cell::new(matches!(size, WindowSize::Resizable { .. })),
            focus: Cell::new(HWND::default()),
            dark: Cell::new(false),
            backdrop: Cell::new(Backdrop::Window),
            dwm_backdrop: Cell::new(false),
            active_paint: Cell::new(true),
            in_size_move: Cell::new(None),
            on_resized: RefCell::new(None),
            on_active: RefCell::new(Vec::new()),
            on_accent_colour: RefCell::new(None),
            on_full_screen: RefCell::new(Vec::new()),
            on_full_screen_finished: RefCell::new(Vec::new()),
            on_maximized: RefCell::new(Vec::new()),
            on_maximize_hovered: RefCell::new(Vec::new()),
            pointer_watch: RefCell::new(None),
        });
        let raw_state = Rc::into_raw(state_rc);
        let hwnd = unsafe {
            CreateWindowExW(
                ex_style,
                WINDOW_CLASS,
                &HSTRING::from(title),
                style,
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
        .expect("Windows creates the page window");

        OPEN_WINDOWS.with(|list| list.borrow_mut().push(hwnd));

        // Request default Windows 11 rounded corners (no-op on Windows 10).
        let corner: DWM_WINDOW_CORNER_PREFERENCE = DWMWCP_DEFAULT;
        let _ = unsafe {
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                (&corner as *const DWM_WINDOW_CORNER_PREFERENCE).cast(),
                size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
            )
        };

        let child = |class: PCWSTR, child_ex: WINDOW_EX_STYLE, child_style: WINDOW_STYLE| unsafe {
            CreateWindowExW(
                child_ex,
                class,
                w!(""),
                WS_CHILD | child_style,
                0,
                0,
                0,
                0,
                Some(hwnd),
                None,
                Some(instance()),
                None,
            )
            .unwrap_or_default()
        };

        if let Some(state) = state(hwnd) {
            let content = child(
                CONTENT_CLASS,
                WS_EX_CONTROLPARENT,
                WS_VISIBLE | WS_CLIPCHILDREN | WS_CLIPSIBLINGS,
            );
            state.content.set(content);

            let top_edge = child(
                CAPTION_CLASS,
                WS_EX_LAYERED | WS_EX_NOREDIRECTIONBITMAP,
                WINDOW_STYLE::default(),
            );
            unsafe {
                SetWindowLongPtrW(top_edge, GWLP_USERDATA, TOP_EDGE);
                let _ = SetLayeredWindowAttributes(top_edge, COLORREF(0), 255, LWA_ALPHA);
            }
            state.top_edge.set(top_edge);

            if matches!(size, WindowSize::Resizable { .. }) {
                let maximise = child(
                    CAPTION_CLASS,
                    WS_EX_LAYERED | WS_EX_NOREDIRECTIONBITMAP,
                    WINDOW_STYLE::default(),
                );
                unsafe {
                    SetWindowLongPtrW(maximise, GWLP_USERDATA, MAXIMISE);
                    let _ = SetLayeredWindowAttributes(maximise, COLORREF(0), 255, LWA_ALPHA);
                }
                state.maximise.set(maximise);
            }

            apply_backdrop(hwnd, &state);
            let _ = unsafe {
                SetWindowPos(
                    hwnd,
                    None,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                )
            };
            arrange(hwnd, &state);
            fill(content, HWND(web_view.view().as_ptr()));
        }

        PageWindow { hwnd }
    }

    pub fn shower(&self) -> impl Fn() + 'static {
        let hwnd = self.hwnd;
        move || show_hwnd(hwnd)
    }

    pub fn show(&self) {
        show_hwnd(self.hwnd);
    }

    pub fn hide(&self) {
        if unsafe { IsWindow(Some(self.hwnd)) }.as_bool() {
            let _ = unsafe { ShowWindow(self.hwnd, SW_HIDE) };
        }
    }

    pub fn close(&self) {
        tear_down(self.hwnd);
    }

    pub fn request_close(&self) {
        if unsafe { IsWindow(Some(self.hwnd)) }.as_bool() {
            let _ = unsafe { PostMessageW(Some(self.hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        }
    }

    pub fn is_maximized(&self) -> bool {
        is_zoomed(self.hwnd)
    }

    pub fn watch_maximized(&self, changed: impl Fn(bool) + 'static) {
        if let Some(state) = state(self.hwnd) {
            state.on_maximized.borrow_mut().push(Rc::new(changed));
        }
    }

    pub fn set_maximize_button(&self, rect: Option<(f64, f64, f64, f64)>) {
        let Some(state) = state(self.hwnd) else {
            return;
        };
        let area = match rect {
            Some((x, y, width, height)) if width > 0.0 && height > 0.0 => {
                let scale = scale_of(self.hwnd);
                RECT {
                    left: (x * scale).round() as i32,
                    top: (y * scale).round() as i32,
                    right: ((x + width) * scale).round() as i32,
                    bottom: ((y + height) * scale).round() as i32,
                }
            }
            _ => RECT::default(),
        };
        state.maximise_area.set(area);
        arrange(self.hwnd, &state);
    }

    pub fn is_maximize_hovered(&self) -> bool {
        state(self.hwnd).is_some_and(|state| state.maximise_hovered.get())
    }

    pub fn watch_maximize_hovered(&self, changed: impl Fn(bool) + 'static) {
        if let Some(state) = state(self.hwnd) {
            state
                .on_maximize_hovered
                .borrow_mut()
                .push(Rc::new(changed));
        }
    }

    pub fn show_system_menu(&self, at: (f64, f64)) {
        if let Some(state) = state(self.hwnd) {
            caption::show_system_menu(self.hwnd, &state, at.0, at.1);
        }
    }

    pub fn set_title(&self, title: &str) {
        if !unsafe { IsWindow(Some(self.hwnd)) }.as_bool() {
            return;
        }
        let len = unsafe { GetWindowTextLengthW(self.hwnd) };
        if len >= 0 {
            let mut buf = vec![0u16; (len as usize) + 1];
            let copied = unsafe { GetWindowTextW(self.hwnd, &mut buf) };
            if copied >= 0 && String::from_utf16_lossy(&buf[..copied as usize]) == title {
                return;
            }
        }
        let _ = unsafe { SetWindowTextW(self.hwnd, &HSTRING::from(title)) };
    }

    pub fn is_active(&self) -> bool {
        is_active(self.hwnd)
    }

    pub fn watch_active(&self, mt: MainThread, changed: impl Fn(bool) + 'static) {
        let Some(state) = state(self.hwnd) else {
            return;
        };
        let hwnd = self.hwnd;
        let last = Cell::new(None);
        state.on_active.borrow_mut().push((
            mt,
            Rc::new(move || {
                let active = is_active(hwnd);
                if last.replace(Some(active)) != Some(active) {
                    changed(active);
                }
            }),
        ));
    }

    pub fn watch_accent_colour(&self, changed: impl Fn() + 'static) {
        if let Some(state) = state(self.hwnd) {
            *state.on_accent_colour.borrow_mut() = Some(Rc::new(changed));
        }
    }

    pub fn bring_forward(&self) {
        if !unsafe { IsWindow(Some(self.hwnd)) }.as_bool() {
            return;
        }
        if let Some(state) = state(self.hwnd)
            && !state.shown.get()
        {
            show_hwnd(self.hwnd);
            return;
        }
        unsafe {
            if IsIconic(self.hwnd).as_bool() {
                let _ = ShowWindow(self.hwnd, SW_RESTORE);
            } else if !IsWindowVisible(self.hwnd).as_bool() {
                let _ = ShowWindow(self.hwnd, SW_SHOW);
            }
            let _ = SetForegroundWindow(self.hwnd);
        }
    }

    pub fn set_active(&self, active: bool) {
        if let Some(state) = state(self.hwnd) {
            state.active_paint.set(active);
        }
    }

    pub fn set_dark(&self, dark: bool) {
        let Some(state) = state(self.hwnd) else {
            return;
        };
        state.dark.set(dark);
        let value = BOOL::from(dark);
        let _ = unsafe {
            DwmSetWindowAttribute(
                self.hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                (&value as *const BOOL).cast(),
                size_of::<BOOL>() as u32,
            )
        };
        invalidate_surface(self.hwnd, &state);
    }

    pub fn set_backdrop(&self, backdrop: Backdrop) {
        let Some(state) = state(self.hwnd) else {
            return;
        };
        if state.backdrop.replace(backdrop) != backdrop {
            apply_backdrop(self.hwnd, &state);
        }
    }
}

impl Drop for PageWindow {
    fn drop(&mut self) {
        self.close();
    }
}
