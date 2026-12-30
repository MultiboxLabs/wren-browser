// Windows' side of platform/window.rs: a real WS_OVERLAPPEDWINDOW wrapping the
// page's WebView child HWND, with a custom client-drawn title bar via
// WM_NCCALCSIZE so native shadows, rounded corners, animations, and Aero Snap
// stay intact.
//
// Files:
// - messages.rs: the window's and its content area's window procedures;
// - backdrop.rs: the system backdrop, or a solid colour where there is none;
// - caption.rs: top resize-border overlay and WM_NCCALCSIZE border helper;
// - covered.rs: which windows are in front of it;
// - frame.rs: sizing, DPI conversion, cascading, placement, and SavedFrame;
// - full_screen.rs: borderless monitor full screen and style/placement restore;
// - state.rs: minimised, maximised, and normal state transitions;
// - pointer.rs: cursor queries and active-only pointer watching;
// - devtools.rs: undocked Chromium DevTools window;
// - key_window.rs: closing standalone non-page top-level windows.

mod backdrop;
mod caption;
mod covered;
mod devtools;
mod frame;
mod full_screen;
mod key_window;
mod messages;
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
use windows::Win32::UI::Input::KeyboardAndMouse::GetActiveWindow;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, HSTRING, PCWSTR, w};
use wren::{MainThread, WebView};

use crate::platform::{Backdrop, WindowKind, WindowSize};
use backdrop::{apply_backdrop, invalidate_surface, paint_background, supports_system_backdrop};
use caption::{
    CAPTION_CLASS, MAXIMISE, TOP_EDGE, arrange, caption_procedure, fixed_border_x, fixed_border_y,
    resize_border_x, resize_border_y,
};
use full_screen::FullScreenRestore;
use messages::{content_procedure, window_procedure};
use pointer::{POINTER_TIMER_ID, PointerWatch};

pub use devtools::DevToolsWindow;
pub use key_window::close_other_key_window;

// A run is not started behind the user's windows on Windows
// (scripts/run/launch.ts opens the app in front), so there is nothing to
// keep behind them yet.
pub fn stay_behind() {}

const WINDOW_CLASS: PCWSTR = w!("WrenBrowserWindow");
const CONTENT_CLASS: PCWSTR = w!("WrenBrowserContent");

type WindowProcedure = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;

// All live PageWindow HWNDs on the main thread, so activation changes in any
// window (including switching away from a window with an owned Chromium bubble)
// trigger `is_active` re-checks across every open window.
thread_local! {
    static OPEN_WINDOWS: RefCell<Vec<HWND>> = const { RefCell::new(Vec::new()) };
}

// Wider than macOS's, for NavigationView's proportions and longer shortcut
// labels, and resized freely in both directions and maximised.
pub const SETTINGS_WINDOW_SIZE: WindowSize = WindowSize::Resizable {
    size: (820.0, 660.0),
    min: (640.0, 400.0),
    fixed_width: false,
};

// A Windows app quits when its last window closes.
pub const QUITS_WITH_LAST_WINDOW: bool = true;

// Windows draws window controls in the page rather than movable native buttons.
pub const HAS_NATIVE_WINDOW_BUTTONS: bool = false;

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
    dark: Cell<bool>,
    backdrop: Cell<Backdrop>,
    dwm_backdrop: Cell<bool>,
    in_size_move: Cell<Option<(i32, i32)>>,
    on_resized: RefCell<Vec<UnitCallback>>,
    on_active: RefCell<Vec<ActiveListener>>,
    on_accent_colour: RefCell<Vec<UnitCallback>>,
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

fn style_for(size: WindowSize) -> WINDOW_STYLE {
    match size {
        WindowSize::Resizable {
            fixed_width: false, ..
        } => WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
        WindowSize::Resizable {
            fixed_width: true, ..
        } => WINDOW_STYLE(WS_OVERLAPPEDWINDOW.0 & !WS_MAXIMIZEBOX.0) | WS_CLIPCHILDREN,
        WindowSize::Fixed(_) => {
            WINDOW_STYLE(WS_OVERLAPPEDWINDOW.0 & !(WS_THICKFRAME.0 | WS_MAXIMIZEBOX.0))
                | WS_CLIPCHILDREN
        }
    }
}

// Shows `hwnd` for the first time, in front.
fn show_in_front(hwnd: HWND, command: SHOW_WINDOW_CMD) {
    unsafe {
        let _ = ShowWindow(hwnd, command);
        let _ = SetForegroundWindow(hwnd);
    }
}

fn show_hwnd(hwnd: HWND) {
    let Some(state) = state(hwnd) else {
        return;
    };
    if state.shown.replace(true) {
        return;
    }
    if state.pending_minimize.replace(false) {
        let _ = unsafe { ShowWindow(hwnd, SW_SHOWMINNOACTIVE) };
    } else if state.pending_maximize.replace(false) {
        show_in_front(hwnd, SW_SHOWMAXIMIZED);
    } else {
        show_in_front(hwnd, SW_SHOW);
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
            WindowSize::Resizable { size, .. } | WindowSize::Fixed(size) => size,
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
            full_screen_allowed: Cell::new(matches!(
                size,
                WindowSize::Resizable {
                    fixed_width: false,
                    ..
                }
            )),
            dark: Cell::new(false),
            backdrop: Cell::new(Backdrop::Window),
            dwm_backdrop: Cell::new(false),
            in_size_move: Cell::new(None),
            on_resized: RefCell::new(Vec::new()),
            on_active: RefCell::new(Vec::new()),
            on_accent_colour: RefCell::new(Vec::new()),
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

            if matches!(
                size,
                WindowSize::Resizable {
                    fixed_width: false,
                    ..
                }
            ) {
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
            // Wren Runtime gives the page the keyboard once the window is in
            // use, and gives it back to whatever had it each time after.
            let _ = web_view.focus();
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

    // macOS's alone: Windows draws the window's buttons in the page.
    pub fn macos_set_buttons(&self, _at: Option<(f64, f64)>) {}

    pub fn is_maximized(&self) -> bool {
        is_zoomed(self.hwnd)
    }

    pub fn watch_maximized(&self, changed: impl Fn(bool) + 'static) {
        if let Some(state) = state(self.hwnd) {
            state.on_maximized.borrow_mut().push(Rc::new(changed));
        }
    }

    pub fn windows_set_maximize_button(&self, rect: Option<(f64, f64, f64, f64)>) {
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

    pub fn windows_is_maximize_hovered(&self) -> bool {
        state(self.hwnd).is_some_and(|state| state.maximise_hovered.get())
    }

    pub fn windows_watch_maximize_hovered(&self, changed: impl Fn(bool) + 'static) {
        if let Some(state) = state(self.hwnd) {
            state
                .on_maximize_hovered
                .borrow_mut()
                .push(Rc::new(changed));
        }
    }

    pub fn windows_show_system_menu(&self, at: (f64, f64)) {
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
            state.on_accent_colour.borrow_mut().push(Rc::new(changed));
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

    // macOS's alone: DWM tracks window activation itself (WM_NCACTIVATE).
    pub fn macos_set_active(&self, _active: bool) {}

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

    pub fn has_backdrop(&self) -> bool {
        state(self.hwnd).is_some_and(|state| state.dwm_backdrop.get())
    }
}

impl Drop for PageWindow {
    fn drop(&mut self) {
        self.close();
    }
}
