// WinUI 3 Fluent 2 colour tokens for native Windows context menus, plus owner
// window dark-mode resolution.

use std::ffi::c_void;

use windows::Win32::Graphics::Direct2D::Common::D2D1_COLOR_F;
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::core::w;

#[derive(Clone, Copy)]
pub(super) struct Palette {
    pub dark: bool,
    pub text_primary: D2D1_COLOR_F,
    pub text_secondary: D2D1_COLOR_F,
    pub text_disabled: D2D1_COLOR_F,
    pub hover_fill: D2D1_COLOR_F,
    pub pressed_fill: D2D1_COLOR_F,
    pub focus_ring: D2D1_COLOR_F,
    pub separator: D2D1_COLOR_F,
    pub surface_stroke: D2D1_COLOR_F,
    /// `0xAABBGGRR` tint passed to DWM's `ACCENT_ENABLE_ACRYLICBLURBEHIND`
    /// (`SetWindowCompositionAttribute`), which stays genuinely blurred even on
    /// `WS_EX_NOACTIVATE` popups where `DWMSBT_TRANSIENTWINDOW` falls back to
    /// an inactive solid grey colour.
    pub acrylic_abgr: u32,
    pub fallback_surface: D2D1_COLOR_F,
    pub fallback_border: D2D1_COLOR_F,
}

impl Palette {
    pub fn for_mode(dark: bool) -> Self {
        if dark {
            Self {
                dark: true,
                // WinUI 3 Dark: TextFillColorPrimary (#FFFFFF)
                text_primary: rgba(255, 255, 255, 1.0),
                // WinUI 3 Dark: TextFillColorSecondary (78.6% white)
                text_secondary: rgba(255, 255, 255, 0.786),
                // WinUI 3 Dark: TextFillColorDisabled (36.3% white)
                text_disabled: rgba(255, 255, 255, 0.363),
                // WinUI 3 Dark: SubtleFillColorSecondary
                hover_fill: rgba(255, 255, 255, 0.08),
                // WinUI 3 Dark: SubtleFillColorTertiary
                pressed_fill: rgba(255, 255, 255, 0.05),
                // Subtle keyboard focus ring
                focus_ring: rgba(255, 255, 255, 0.85),
                // WinUI 3 Dark: DividerStrokeColorDefault
                separator: rgba(255, 255, 255, 0.085),
                // WinUI 3 Dark: SurfaceStrokeColorFlyout
                surface_stroke: rgba(255, 255, 255, 0.085),
                // Deep charcoal `#1F1F1F` frosted Acrylic (~76% tint over live blur)
                acrylic_abgr: abgr(31, 31, 31, 195),
                // Opaque fallback when transparency is disabled (#1F1F1F)
                fallback_surface: rgba(31, 31, 31, 1.0),
                fallback_border: rgba(255, 255, 255, 0.10),
            }
        } else {
            Self {
                dark: false,
                // WinUI 3 Light: TextFillColorPrimary (89.6% black)
                text_primary: rgba(0, 0, 0, 0.896),
                // WinUI 3 Light: TextFillColorSecondary (60.6% black)
                text_secondary: rgba(0, 0, 0, 0.606),
                // WinUI 3 Light: TextFillColorDisabled (36.1% black)
                text_disabled: rgba(0, 0, 0, 0.361),
                // WinUI 3 Light: SubtleFillColorSecondary (tuned for crisp legibility over Acrylic)
                hover_fill: rgba(0, 0, 0, 0.045),
                // WinUI 3 Light: SubtleFillColorTertiary
                pressed_fill: rgba(0, 0, 0, 0.028),
                // Subtle keyboard focus ring
                focus_ring: rgba(0, 0, 0, 0.85),
                // WinUI 3 Light: DividerStrokeColorDefault
                separator: rgba(0, 0, 0, 0.075),
                // WinUI 3 Light: SurfaceStrokeColorFlyout
                surface_stroke: rgba(0, 0, 0, 0.07),
                // Crisp bright white `#FCFCFC` frosted Acrylic (~76% tint over live blur)
                acrylic_abgr: abgr(252, 252, 252, 195),
                // Opaque fallback when transparency is disabled (#F9F9F9)
                fallback_surface: rgba(249, 249, 249, 1.0),
                fallback_border: rgba(0, 0, 0, 0.09),
            }
        }
    }
}

pub(super) fn rgba(r: u8, g: u8, b: u8, a: f32) -> D2D1_COLOR_F {
    D2D1_COLOR_F {
        r: f32::from(r) / 255.0,
        g: f32::from(g) / 255.0,
        b: f32::from(b) / 255.0,
        a,
    }
}

const fn abgr(r: u8, g: u8, b: u8, a: u8) -> u32 {
    ((a as u32) << 24) | ((b as u32) << 16) | ((g as u32) << 8) | (r as u32)
}

/// Whether Windows Transparency Effects are enabled in Personalisation → Colours.
pub(super) fn transparency_enabled() -> bool {
    let mut value = 1u32;
    let mut size = size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("EnableTransparency"),
            RRF_RT_REG_DWORD,
            None,
            Some((&mut value as *mut u32).cast::<c_void>()),
            Some(&mut size),
        )
    };
    status.is_err() || value != 0
}

/// Resolves whether the context menu should render in dark mode.
/// Like macOS `NSMenu` and Wren's `data-scheme="system"` popovers/tooltips,
/// menus follow Windows' system Light/Dark preference (`AppsUseLightTheme`),
/// while Incognito windows (`force_dark = true`) always stay dark.
pub(super) fn is_dark_for_menu(force_dark: bool) -> bool {
    force_dark || system_prefers_dark()
}

fn system_prefers_dark() -> bool {
    let mut value = 1u32;
    let mut size = size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&mut value as *mut u32).cast::<c_void>()),
            Some(&mut size),
        )
    };
    status.is_ok() && value == 0
}
