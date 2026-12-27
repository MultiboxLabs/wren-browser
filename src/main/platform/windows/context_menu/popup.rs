// A panel's window: a popup that never takes the keyboard, its Acrylic surface,
// and its timers. It is destroyed as its `Popup` is dropped, which sends messages,
// so never while the session is borrowed (session.rs). Uses `SetWindowCompositionAttribute(ACCENT_ENABLE_ACRYLICBLURBEHIND)`
// + `DWMWCP_ROUND` + `DWMWA_CLOAK` so non-activating (`WS_EX_NOACTIVATE`) popups
// stay genuinely blurred without flashing on reveal.

use std::ffi::c_void;
use std::sync::Once;

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{
    DWM_WINDOW_CORNER_PREFERENCE, DWMWA_CLOAK, DWMWA_USE_IMMERSIVE_DARK_MODE,
    DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmExtendFrameIntoClientArea, DwmFlush,
    DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{InvalidateRect, RDW_INVALIDATE, RDW_UPDATENOW, RedrawWindow};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, PCWSTR, s, w};

use super::messages::menu_procedure;
use super::theme::{Palette, transparency_enabled};
use crate::platform::windows::system::os_version_numbers;

const MENU_CLASS: PCWSTR = w!("WrenFluentContextMenu");

/// A popup's timers, by their IDs.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(usize)]
pub(super) enum Timer {
    /// Opens the submenu the pointer rests on.
    OpenSubmenu = 1,
    /// Closes the open submenu, unless the pointer gets to it first.
    CloseSubmenu = 2,
    /// Ticks as the popup opens.
    Opening = 3,
}

impl Timer {
    const ALL: [Timer; 3] = [Timer::OpenSubmenu, Timer::CloseSubmenu, Timer::Opening];

    pub fn from_id(id: usize) -> Option<Timer> {
        Self::ALL.into_iter().find(|timer| *timer as usize == id)
    }

    fn after_ms(self) -> u32 {
        match self {
            Timer::OpenSubmenu => 160,
            Timer::CloseSubmenu => 240,
            Timer::Opening => 8,
        }
    }
}

/// A popup's window, which goes with it.
pub(super) struct Popup {
    pub hwnd: HWND,
    /// What is behind it shows through, blurred.
    pub acrylic: bool,
}

impl Drop for Popup {
    fn drop(&mut self) {
        if unsafe { IsWindow(Some(self.hwnd)) }.as_bool() {
            for timer in Timer::ALL {
                stop_timer(self.hwnd, timer);
            }
            let _ = unsafe { DestroyWindow(self.hwnd) };
        }
    }
}

fn supports_rounded_corners() -> bool {
    os_version_numbers().is_some_and(|(major, _, build)| major >= 10 && build >= 22000)
}

fn register_class() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let instance = unsafe { GetModuleHandleW(None) }.unwrap_or_default();
        let cursor = unsafe { LoadCursorW(None, IDC_ARROW) }.unwrap_or_default();
        let style = if supports_rounded_corners() {
            WNDCLASS_STYLES(0)
        } else {
            CS_DROPSHADOW
        };
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            style,
            lpfnWndProc: Some(menu_procedure),
            hInstance: instance.into(),
            hCursor: cursor,
            lpszClassName: MENU_CLASS,
            ..Default::default()
        };
        unsafe { RegisterClassExW(&class) };
    });
}

impl Popup {
    /// Makes the window at `bounds`, out of sight until `show`.
    pub fn new(owner: HWND, bounds: RECT, palette: &Palette) -> Result<Popup, String> {
        register_class();
        let hwnd = create_window(owner, bounds)?;
        let acrylic = apply_dwm_surface(hwnd, palette);
        set_cloaked(hwnd, true);
        Ok(Popup { hwnd, acrylic })
    }
}

fn create_window(owner: HWND, bounds: RECT) -> Result<HWND, String> {
    let instance = unsafe { GetModuleHandleW(None) }.unwrap_or_default();
    let ex_style = WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
    let style = WS_POPUP | WS_CLIPSIBLINGS | WS_CLIPCHILDREN;
    unsafe {
        CreateWindowExW(
            ex_style,
            MENU_CLASS,
            PCWSTR::null(),
            style,
            bounds.left,
            bounds.top,
            bounds.right - bounds.left,
            bounds.bottom - bounds.top,
            Some(owner),
            None,
            Some(instance.into()),
            None,
        )
    }
    .map_err(|e| format!("CreateWindowExW failed for context menu: {e}"))
}

pub(super) fn animations_enabled() -> bool {
    let mut enabled = BOOL::from(true);
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&mut enabled as *mut BOOL).cast::<c_void>()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    ok.is_err() || enabled.as_bool()
}

/// Shows the popup at `bounds`, with its first frame drawn.
pub(super) fn show(hwnd: HWND, bounds: RECT) {
    // Show while still DWM-cloaked, synchronously paint Frame 0, flush DWM
    // so the painted surface is latched, then uncloak: zero flash.
    place(hwnd, bounds);
    redraw(hwnd);
    let _ = unsafe { DwmFlush() };
    set_cloaked(hwnd, false);
}

/// Moves the popup to `bounds`, over every other window.
pub(super) fn place(hwnd: HWND, bounds: RECT) {
    set_position(
        hwnd,
        Some(HWND_TOPMOST),
        bounds,
        SWP_NOACTIVATE | SWP_SHOWWINDOW,
    );
}

/// Moves the popup to `bounds` as it opens, without drawing it.
pub(super) fn resize(hwnd: HWND, bounds: RECT) {
    set_position(
        hwnd,
        None,
        bounds,
        SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOREDRAW,
    );
}

fn set_position(hwnd: HWND, after: Option<HWND>, bounds: RECT, flags: SET_WINDOW_POS_FLAGS) {
    let _ = unsafe {
        SetWindowPos(
            hwnd,
            after,
            bounds.left,
            bounds.top,
            bounds.right - bounds.left,
            bounds.bottom - bounds.top,
            flags,
        )
    };
}

/// Where the popup is on the screen.
pub(super) fn bounds(hwnd: HWND) -> RECT {
    let mut bounds = RECT::default();
    let _ = unsafe { GetWindowRect(hwnd, &mut bounds) };
    bounds
}

/// Has the popup draw again, from the event loop.
pub(super) fn invalidate(hwnd: HWND) {
    let _ = unsafe { InvalidateRect(Some(hwnd), None, false) };
}

/// Draws the popup now.
pub(super) fn redraw(hwnd: HWND) {
    let _ = unsafe { RedrawWindow(Some(hwnd), None, None, RDW_INVALIDATE | RDW_UPDATENOW) };
}

/// Has the popup hear once, by `WM_MOUSELEAVE`, that the pointer left it.
pub(super) fn hear_leave(hwnd: HWND) {
    let mut track = TRACKMOUSEEVENT {
        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
        dwFlags: TME_LEAVE,
        hwndTrack: hwnd,
        dwHoverTime: 0,
    };
    let _ = unsafe { TrackMouseEvent(&mut track) };
}

pub(super) fn start_timer(hwnd: HWND, timer: Timer) {
    unsafe { SetTimer(Some(hwnd), timer as usize, timer.after_ms(), None) };
}

pub(super) fn stop_timer(hwnd: HWND, timer: Timer) {
    let _ = unsafe { KillTimer(Some(hwnd), timer as usize) };
}

fn set_cloaked(hwnd: HWND, cloaked: bool) {
    let val = BOOL::from(cloaked);
    let _ = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_CLOAK,
            (&val as *const BOOL).cast::<c_void>(),
            size_of::<BOOL>() as u32,
        )
    };
}

fn apply_dwm_surface(hwnd: HWND, palette: &Palette) -> bool {
    let dark_val = BOOL::from(palette.dark);
    let _ = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&dark_val as *const BOOL).cast(),
            size_of::<BOOL>() as u32,
        )
    };
    if supports_rounded_corners() {
        let corner = DWMWCP_ROUND;
        let _ = unsafe {
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                (&corner as *const DWM_WINDOW_CORNER_PREFERENCE).cast(),
                size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
            )
        };
    }
    if !transparency_enabled() {
        return false;
    }
    let margins = MARGINS {
        cxLeftWidth: -1,
        cxRightWidth: -1,
        cyTopHeight: -1,
        cyBottomHeight: -1,
    };
    if unsafe { DwmExtendFrameIntoClientArea(hwnd, &margins) }.is_err() {
        return false;
    }
    // Use `SetWindowCompositionAttribute(ACCENT_ENABLE_ACRYLICBLURBEHIND)`
    // rather than `DWMSBT_TRANSIENTWINDOW`: `DWMSBT_TRANSIENTWINDOW` drops to
    // its inactive solid fallback (`#D3D3D3` light / `#2C2C2C` dark) on
    // `WS_EX_NOACTIVATE` popups, whereas `ACCENT_ENABLE_ACRYLICBLURBEHIND`
    // stays genuinely blurred with our exact light (`#FCFCFC`) / dark (`#1F1F1F`)
    // tint and clips cleanly to Windows 11's `DWMWCP_ROUND` corners.
    set_acrylic_blur_behind(hwnd, palette.acrylic_abgr)
}

#[repr(C)]
struct AccentPolicy {
    accent_state: u32,
    accent_flags: u32,
    gradient_color: u32,
    animation_id: u32,
}

#[repr(C)]
struct WindowCompositionAttribData {
    attrib: u32,
    pv_data: *mut c_void,
    cb_data: usize,
}

fn set_acrylic_blur_behind(hwnd: HWND, abgr: u32) -> bool {
    const WCA_ACCENT_POLICY: u32 = 19;
    const ACCENT_ENABLE_ACRYLICBLURBEHIND: u32 = 4;
    const ACCENT_USE_GRADIENT_COLOR: u32 = 2;

    type SetWindowCompositionAttribute =
        unsafe extern "system" fn(HWND, *mut WindowCompositionAttribData) -> BOOL;

    let Ok(user32) = (unsafe { GetModuleHandleW(w!("user32.dll")) }) else {
        return false;
    };
    let Some(proc) = (unsafe { GetProcAddress(user32, s!("SetWindowCompositionAttribute")) })
    else {
        return false;
    };
    let set_attrib: SetWindowCompositionAttribute = unsafe { std::mem::transmute(proc) };
    let mut policy = AccentPolicy {
        accent_state: ACCENT_ENABLE_ACRYLICBLURBEHIND,
        accent_flags: ACCENT_USE_GRADIENT_COLOR,
        gradient_color: abgr,
        animation_id: 0,
    };
    let mut data = WindowCompositionAttribData {
        attrib: WCA_ACCENT_POLICY,
        pv_data: (&mut policy as *mut AccentPolicy).cast::<c_void>(),
        cb_data: size_of::<AccentPolicy>(),
    };
    unsafe { set_attrib(hwnd, &mut data) }.as_bool()
}
