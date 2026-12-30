// What shows behind a window's page: Windows 11's system backdrop (Mica,
// Mica Alt or Acrylic) where DWM draws one, or a solid colour for the
// scheme where it can't.

use super::*;

// Solid fallback background colours (COLORREF is 0x00BBGGRR) used on Windows 10
// or whenever DWM system backdrop is unavailable. Chromium paints over them
// where the page is, so the page draws the same colours itself
// (`--fluent-backdrop` in the renderer's fluent.css).
//
// TODO(Wren Runtime): let these colours show through the page, once Chromium
// no longer paints under a `transparent` web view. The content window must
// then lose WS_CLIPCHILDREN where there is no system backdrop, as it keeps
// this paint out from under the page. The page's own background goes with
// all that serves it: `has_backdrop`, `appWindow.hasBackdrop`,
// `useHasBackdrop`, `data-no-backdrop`, `--fluent-backdrop` and
// backdrop.windows.css.
const LIGHT_FALLBACK: COLORREF = COLORREF(0x00F3_F3F3);
const DARK_FALLBACK: COLORREF = COLORREF(0x0020_2020);

pub(super) fn supports_system_backdrop() -> bool {
    super::super::system::os_version_numbers()
        .is_some_and(|(major, _, build)| major > 10 || (major == 10 && build >= 22621))
}

pub(super) fn paint_background(hwnd: HWND, hdc: HDC, state: &State) {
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

pub(super) fn apply_backdrop(hwnd: HWND, state: &State) {
    if !supports_system_backdrop() {
        state.dwm_backdrop.set(false);
        invalidate_surface(hwnd, state);
        return;
    }
    // Mica Alt tints more strongly than Mica, so it goes under a theme, which
    // would hide Mica's tint. With little or nothing drawn over it, it glares.
    let kind: DWM_SYSTEMBACKDROP_TYPE = match state.backdrop.get() {
        Backdrop::Window => DWMSBT_TABBEDWINDOW,
        Backdrop::Bare | Backdrop::Sidebar => DWMSBT_MAINWINDOW,
        Backdrop::Panel => DWMSBT_TRANSIENTWINDOW,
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

pub(super) fn invalidate_surface(hwnd: HWND, state: &State) {
    unsafe {
        let _ = InvalidateRect(Some(hwnd), None, true);
        let content = state.content.get();
        if !content.is_invalid() {
            let _ = InvalidateRect(Some(content), None, true);
        }
    }
}
