// Win32 popup HWND lifecycle and DWM Acrylic surface setup for native Windows
// context menus. Uses `SetWindowCompositionAttribute(ACCENT_ENABLE_ACRYLICBLURBEHIND)`
// + `DWMWCP_ROUND` + `DWMWA_CLOAK` so non-activating (`WS_EX_NOACTIVATE`) popups
// stay genuinely blurred without flashing on reveal.

use std::ffi::c_void;
use std::sync::Once;
use std::time::Instant;

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{
    DWM_WINDOW_CORNER_PREFERENCE, DWMWA_CLOAK, DWMWA_USE_IMMERSIVE_DARK_MODE,
    DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmExtendFrameIntoClientArea, DwmFlush,
    DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{RDW_INVALIDATE, RDW_UPDATENOW, RedrawWindow};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{BOOL, PCWSTR, s, w};

use super::input::menu_wnd_proc;
use super::theme::{Palette, transparency_enabled};
use super::{ACTIVE, OPEN_ANIM_TIMER, SUBMENU_CLOSE_TIMER, SUBMENU_OPEN_TIMER};
use crate::platform::windows::system::os_version_numbers;

const MENU_CLASS: PCWSTR = w!("WrenFluentContextMenu");
const OPEN_ANIM_TICK_MS: u32 = 8;
const OPEN_START_HEIGHT_RATIO: f32 = 0.72;

pub(super) fn supports_rounded_corners() -> bool {
    os_version_numbers().is_some_and(|(major, _, build)| major >= 10 && build >= 22000)
}

pub(super) fn register_class() {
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
            lpfnWndProc: Some(menu_wnd_proc),
            hInstance: instance.into(),
            hCursor: cursor,
            lpszClassName: MENU_CLASS,
            ..Default::default()
        };
        unsafe { RegisterClassExW(&class) };
    });
}

pub(super) fn create_popup_hwnd(
    owner: HWND,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    palette: Palette,
) -> Result<(HWND, bool), String> {
    let instance = unsafe { GetModuleHandleW(None) }.unwrap_or_default();
    let ex_style = WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
    let style = WS_POPUP | WS_CLIPSIBLINGS | WS_CLIPCHILDREN;
    let hwnd = unsafe {
        CreateWindowExW(
            ex_style,
            MENU_CLASS,
            PCWSTR::null(),
            style,
            x,
            y,
            width,
            height,
            Some(owner),
            None,
            Some(instance.into()),
            None,
        )
    }
    .map_err(|e| format!("CreateWindowExW failed for context menu: {e}"))?;

    let acrylic = apply_dwm_surface(hwnd, palette);
    set_cloaked(hwnd, true);
    Ok((hwnd, acrylic))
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

pub(super) fn initial_open_bounds(
    final_rect: RECT,
    opened_upward: bool,
    animate: bool,
) -> (i32, i32) {
    let full_h = final_rect.bottom - final_rect.top;
    if !animate || full_h <= 40 {
        return (final_rect.top, full_h);
    }
    let start_h = ((full_h as f32) * OPEN_START_HEIGHT_RATIO)
        .round()
        .clamp(40.0, full_h as f32) as i32;
    let start_y = if opened_upward {
        final_rect.bottom - start_h
    } else {
        final_rect.top
    };
    (start_y, start_h)
}

pub(super) fn show_popup_hwnd(hwnd: HWND, x: i32, y: i32, width: i32, height: i32, animate: bool) {
    unsafe {
        // Show while still DWM-cloaked, synchronously paint Frame 0, flush DWM
        // so the painted surface is latched, then uncloak — zero flash.
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            x,
            y,
            width,
            height,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        let _ = RedrawWindow(Some(hwnd), None, None, RDW_INVALIDATE | RDW_UPDATENOW);
        let _ = DwmFlush();
        set_cloaked(hwnd, false);
        if animate {
            // Start the animation clock AFTER uncloak so DwmFlush() never eats
            // the opening frames.
            ACTIVE.with(|cell| {
                if let Some(session) = cell.borrow_mut().as_mut()
                    && let Some(panel) = session.panels.iter_mut().find(|p| p.hwnd == hwnd)
                {
                    panel.open_started = Some(Instant::now());
                }
            });
            let _ = SetTimer(Some(hwnd), OPEN_ANIM_TIMER, OPEN_ANIM_TICK_MS, None);
        }
    }
}

pub(super) fn destroy_hwnds(hwnds: &[HWND]) {
    for &hwnd in hwnds.iter().rev() {
        if !hwnd.is_invalid() && unsafe { IsWindow(Some(hwnd)) }.as_bool() {
            unsafe {
                let _ = KillTimer(Some(hwnd), SUBMENU_OPEN_TIMER);
                let _ = KillTimer(Some(hwnd), SUBMENU_CLOSE_TIMER);
                let _ = KillTimer(Some(hwnd), OPEN_ANIM_TIMER);
                let _ = DestroyWindow(hwnd);
            }
        }
    }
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

fn apply_dwm_surface(hwnd: HWND, palette: Palette) -> bool {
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
