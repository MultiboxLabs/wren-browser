// Where a page's window is and how large, converting cleanly between logical
// DIPs (WindowSize, content_size, PopupContent::Logical, margins) and physical
// virtual-screen pixels (RequestedBounds, PopupContent::Requested, SavedFrame).

use std::rc::Rc;

use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTONULL,
    MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint, MonitorFromRect, MonitorFromWindow,
};
use windows::Win32::UI::HiDpi::{
    AdjustWindowRectExForDpi, GetDpiForMonitor, GetDpiForSystem, GetDpiForWindow, MDT_EFFECTIVE_DPI,
};
use windows::Win32::UI::WindowsAndMessaging::*;
use wren::{RequestedBounds, WindowState};

use super::{PageWindow, State, client_rect, is_zoomed, scale_of, state, window_rect};
use crate::platform::{PopupContent, SavedFrame, WindowSize};

fn monitor_dpi(monitor: HMONITOR) -> u32 {
    let mut dpi_x = 0u32;
    let mut dpi_y = 0u32;
    if unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) }.is_ok()
        && dpi_x > 0
    {
        return dpi_x;
    }
    unsafe { GetDpiForSystem() }.max(96)
}

fn monitor_info(monitor: HMONITOR) -> MONITORINFO {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let _ = unsafe { GetMonitorInfoW(monitor, &mut info) };
    info
}

fn cursor_monitor() -> HMONITOR {
    let mut pt = POINT::default();
    let _ = unsafe { GetCursorPos(&mut pt) };
    unsafe { MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST) }
}

// Outer window dimensions (physical pixels) for a given physical client size,
// accounting for our WM_NCCALCSIZE collapsing the top title bar to 0 while
// preserving side and bottom borders.
fn outer_for_client_px(
    style: WINDOW_STYLE,
    ex_style: WINDOW_EX_STYLE,
    dpi: u32,
    client_w: i32,
    client_h: i32,
) -> (i32, i32) {
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: client_w.max(1),
        bottom: client_h.max(1),
    };
    let _ = unsafe { AdjustWindowRectExForDpi(&mut rect, style, false, ex_style, dpi.max(96)) };
    (rect.right - rect.left, rect.bottom)
}

fn outer_for_content_dips(
    style: WINDOW_STYLE,
    ex_style: WINDOW_EX_STYLE,
    dpi: u32,
    content_dips: (f64, f64),
) -> (i32, i32) {
    let scale = f64::from(dpi.max(96)) / 96.0;
    let cw = (content_dips.0 * scale).round() as i32;
    let ch = (content_dips.1 * scale).round() as i32;
    outer_for_client_px(style, ex_style, dpi, cw, ch)
}

fn window_styles(hwnd: HWND) -> (WINDOW_STYLE, WINDOW_EX_STYLE) {
    let style = WINDOW_STYLE(unsafe { GetWindowLongW(hwnd, GWL_STYLE) } as u32);
    let ex_style = WINDOW_EX_STYLE(unsafe { GetWindowLongW(hwnd, GWL_EXSTYLE) } as u32);
    (style, ex_style)
}

fn min_content_dips(size: WindowSize) -> (f64, f64) {
    match size {
        WindowSize::Resizable {
            size,
            min,
            fixed_width,
        } => {
            if fixed_width {
                (size.0, min.1)
            } else {
                min
            }
        }
        WindowSize::Fixed(size) => size,
    }
}

fn min_outer_px(hwnd: HWND, state: &State, dpi: u32) -> (i32, i32) {
    let (style, ex_style) = window_styles(hwnd);
    outer_for_content_dips(style, ex_style, dpi, min_content_dips(state.size_kind))
}

pub(super) fn initial_centered_rect(
    style: WINDOW_STYLE,
    ex_style: WINDOW_EX_STYLE,
    content_dips: (f64, f64),
) -> (i32, i32, i32, i32) {
    let monitor = cursor_monitor();
    let dpi = monitor_dpi(monitor);
    let (width, height) = outer_for_content_dips(style, ex_style, dpi, content_dips);
    let work = monitor_info(monitor).rcWork;
    let x = work.left + (work.right - work.left - width) / 2;
    let y = work.top + ((work.bottom - work.top - height) / 2).max(0);
    (x, y, width, height)
}

pub(super) fn apply_min_max_info(hwnd: HWND, state: &State, info: &mut MINMAXINFO) {
    if state.full_screen.get().is_some() {
        return;
    }
    let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);
    let (min_w, min_h) = min_outer_px(hwnd, state, dpi);
    info.ptMinTrackSize = POINT { x: min_w, y: min_h };
    match state.size_kind {
        WindowSize::Fixed(_) => {
            info.ptMaxTrackSize = POINT { x: min_w, y: min_h };
        }
        WindowSize::Resizable {
            fixed_width: true, ..
        } => {
            info.ptMaxTrackSize.x = min_w;
        }
        WindowSize::Resizable {
            fixed_width: false, ..
        } => {}
    }
}

// Clamps `rect` to stay `margin` pixels inside `work`, applying right/bottom
// before left/top so a window larger than the monitor keeps its top-left on
// screen.
fn kept_inside(rect: RECT, work: RECT, margin: i32) -> RECT {
    let w = rect.right - rect.left;
    let h = rect.bottom - rect.top;
    let left = work.left + margin;
    let right = work.right - margin;
    let top = work.top + margin;
    let bottom = work.bottom - margin;
    let x = rect.left.min(right - w).max(left);
    let y = rect.top.min(bottom - h).max(top);
    RECT {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    }
}

fn fitted_outer(desired: (i32, i32), min: (i32, i32), work: RECT, margin: i32) -> (i32, i32) {
    let max_w = (work.right - work.left - 2 * margin).max(min.0);
    let max_h = (work.bottom - work.top - 2 * margin).max(min.1);
    (
        desired.0.min(max_w).max(min.0),
        desired.1.min(max_h).max(min.1),
    )
}

fn popup_outer_and_origin(
    hwnd: HWND,
    state: &State,
    content: PopupContent,
    extra_height_dips: f64,
    dpi: u32,
) -> ((i32, i32), Option<(i32, i32)>) {
    let (style, ex_style) = window_styles(hwnd);
    let scale = f64::from(dpi.max(96)) / 96.0;
    let (min_w, min_h) = min_outer_px(hwnd, state, dpi);
    let ((raw_w, raw_h), origin) = match content {
        PopupContent::Logical((w, h)) => (
            outer_for_content_dips(style, ex_style, dpi, (w, h + extra_height_dips)),
            None,
        ),
        PopupContent::Requested(bounds) => {
            let cw = bounds.width.round() as i32;
            let ch = (bounds.height + extra_height_dips * scale).round() as i32;
            let outer = outer_for_client_px(style, ex_style, dpi, cw, ch);
            let origin = bounds
                .origin
                .map(|(x, y)| (x.round() as i32, y.round() as i32));
            (outer, origin)
        }
    };
    ((raw_w.max(min_w), raw_h.max(min_h)), origin)
}

fn is_on_screen(rect: RECT) -> bool {
    !unsafe { MonitorFromRect(&rect, MONITOR_DEFAULTTONULL) }.is_invalid()
}

// Primary monitor work-area offset needed to convert GetWindowPlacement's
// workspace coordinates to virtual-screen coordinates when the taskbar is at
// the top or left edge.
fn primary_work_offset() -> (i32, i32) {
    let primary = unsafe { MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY) };
    let info = monitor_info(primary);
    (
        info.rcWork.left - info.rcMonitor.left,
        info.rcWork.top - info.rcMonitor.top,
    )
}

fn normal_screen_rect(hwnd: HWND) -> RECT {
    if !is_zoomed(hwnd) && !unsafe { IsIconic(hwnd) }.as_bool() {
        return window_rect(hwnd);
    }
    let mut placement = WINDOWPLACEMENT {
        length: size_of::<WINDOWPLACEMENT>() as u32,
        ..Default::default()
    };
    if unsafe { GetWindowPlacement(hwnd, &mut placement) }.is_err() {
        return window_rect(hwnd);
    }
    let (dx, dy) = primary_work_offset();
    let r = placement.rcNormalPosition;
    RECT {
        left: r.left + dx,
        top: r.top + dy,
        right: r.right + dx,
        bottom: r.bottom + dy,
    }
}

fn set_outer_rect(hwnd: HWND, rect: RECT) {
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            None,
            rect.left,
            rect.top,
            rect.right - rect.left,
            rect.bottom - rect.top,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}

impl PageWindow {
    fn cascaded_rect(&self, size: (i32, i32)) -> Option<RECT> {
        const STEP_DIPS: f64 = 26.0;
        if self.is_full_screen() {
            return None;
        }
        let base = normal_screen_rect(self.hwnd);
        let step = (STEP_DIPS * scale_of(self.hwnd)).round() as i32;
        let candidate = RECT {
            left: base.left + step,
            top: base.top + step,
            right: base.left + step + size.0,
            bottom: base.top + step + size.1,
        };
        let monitor = unsafe { MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST) };
        let work = monitor_info(monitor).rcWork;
        Some(kept_inside(candidate, work, 0))
    }

    pub fn cascade_from(&self, other: &PageWindow) {
        let base = normal_screen_rect(other.hwnd);
        let size = (base.right - base.left, base.bottom - base.top);
        if let Some(rect) = other.cascaded_rect(size) {
            set_outer_rect(self.hwnd, rect);
        }
    }

    pub fn place_as_asked(
        &self,
        content: PopupContent,
        extra_height: f64,
        near: Option<&PageWindow>,
    ) {
        let Some(state) = state(self.hwnd) else {
            return;
        };
        let target_monitor = match content {
            PopupContent::Requested(RequestedBounds {
                origin: Some((x, y)),
                ..
            }) => {
                let pt = POINT {
                    x: x.round() as i32,
                    y: y.round() as i32,
                };
                let m = unsafe { MonitorFromPoint(pt, MONITOR_DEFAULTTONULL) };
                if !m.is_invalid() {
                    m
                } else {
                    near.map(|w| unsafe { MonitorFromWindow(w.hwnd, MONITOR_DEFAULTTONEAREST) })
                        .unwrap_or_else(cursor_monitor)
                }
            }
            _ => near
                .map(|w| unsafe { MonitorFromWindow(w.hwnd, MONITOR_DEFAULTTONEAREST) })
                .unwrap_or_else(cursor_monitor),
        };
        let dpi = monitor_dpi(target_monitor);
        let ((w, h), origin) =
            popup_outer_and_origin(self.hwnd, &state, content, extra_height, dpi);
        let asked = origin
            .map(|(x, y)| RECT {
                left: x,
                top: y,
                right: x + w,
                bottom: y + h,
            })
            .filter(|&rect| is_on_screen(rect));
        let rect = asked
            .or_else(|| near?.cascaded_rect((w, h)))
            .unwrap_or_else(|| {
                let work = monitor_info(target_monitor).rcWork;
                let x = work.left + (work.right - work.left - w) / 2;
                let y = work.top + ((work.bottom - work.top - h) / 2).max(0);
                RECT {
                    left: x,
                    top: y,
                    right: x + w,
                    bottom: y + h,
                }
            });
        set_outer_rect(self.hwnd, rect);
    }

    pub fn place_at_pointer(&self, size: (f64, f64), margin: f64) {
        let Some(state) = state(self.hwnd) else {
            return;
        };
        let mut pt = POINT::default();
        let _ = unsafe { GetCursorPos(&mut pt) };
        let monitor = unsafe { MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST) };
        let dpi = monitor_dpi(monitor);
        let scale = f64::from(dpi) / 96.0;
        let work = monitor_info(monitor).rcWork;
        let margin_px = (margin * scale).round() as i32;
        let (style, ex_style) = window_styles(self.hwnd);
        let desired = outer_for_content_dips(style, ex_style, dpi, size);
        let min = min_outer_px(self.hwnd, &state, dpi);
        let (w, h) = fitted_outer(desired, min, work, margin_px);
        let rect = RECT {
            left: pt.x - w / 2,
            top: pt.y - h / 2,
            right: pt.x - w / 2 + w,
            bottom: pt.y - h / 2 + h,
        };
        set_outer_rect(self.hwnd, kept_inside(rect, work, margin_px));
    }

    pub fn resize_from_top(&self, content: PopupContent, extra_height: f64, margin: f64) {
        let Some(state) = state(self.hwnd) else {
            return;
        };
        let old = window_rect(self.hwnd);
        let monitor = unsafe { MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST) };
        let dpi = monitor_dpi(monitor);
        let scale = f64::from(dpi) / 96.0;
        let work = monitor_info(monitor).rcWork;
        let margin_px = (margin * scale).round() as i32;
        let (desired, _) = popup_outer_and_origin(self.hwnd, &state, content, extra_height, dpi);
        let min = min_outer_px(self.hwnd, &state, dpi);
        let (w, h) = fitted_outer(desired, min, work, margin_px);
        let old_w = old.right - old.left;
        let left = old.left + (old_w - w) / 2;
        let top = old.top;
        let rect = RECT {
            left,
            top,
            right: left + w,
            bottom: top + h,
        };
        set_outer_rect(self.hwnd, kept_inside(rect, work, margin_px));
    }

    pub fn content_size(&self) -> (f64, f64) {
        let client = client_rect(self.hwnd);
        let scale = scale_of(self.hwnd);
        (
            f64::from(client.right) / scale,
            f64::from(client.bottom) / scale,
        )
    }

    pub fn watch_resized(&self, resized: impl Fn() + 'static) {
        if let Some(state) = state(self.hwnd) {
            *state.on_resized.borrow_mut() = Some(Rc::new(resized));
        }
    }

    pub fn restore_frame(&self, bounds: RequestedBounds) {
        let Some(state) = state(self.hwnd) else {
            return;
        };
        let current = window_rect(self.hwnd);
        let (x, y) = match bounds.origin {
            Some((x, y)) => (x.round() as i32, y.round() as i32),
            None => (current.left, current.top),
        };
        let raw = RECT {
            left: x,
            top: y,
            right: x + bounds.width.round() as i32,
            bottom: y + bounds.height.round() as i32,
        };
        let monitor = unsafe { MonitorFromRect(&raw, MONITOR_DEFAULTTONEAREST) };
        let dpi = monitor_dpi(monitor);
        let work = monitor_info(monitor).rcWork;
        let (min_w, min_h) = min_outer_px(self.hwnd, &state, dpi);
        let w = (raw.right - raw.left).max(min_w);
        let h = (raw.bottom - raw.top).max(min_h);
        let candidate = RECT {
            left: x,
            top: y,
            right: x + w,
            bottom: y + h,
        };
        // Keep the window reachable on a display if the saved monitor is gone
        // or its top edge would sit outside the work area.
        let rect = if is_on_screen(candidate) && candidate.top >= work.top {
            candidate
        } else {
            kept_inside(candidate, work, 0)
        };
        set_outer_rect(self.hwnd, rect);
    }

    pub fn restore_saved_frame(&self, saved: SavedFrame) {
        self.restore_frame(saved.bounds);
        if saved.maximized {
            self.set_state(WindowState::Zoomed);
        }
    }

    pub fn frame(&self) -> Option<SavedFrame> {
        if self.is_full_screen() {
            return None;
        }
        let state = state(self.hwnd)?;
        let rect = normal_screen_rect(self.hwnd);
        Some(SavedFrame {
            bounds: RequestedBounds {
                origin: Some((f64::from(rect.left), f64::from(rect.top))),
                width: f64::from(rect.right - rect.left),
                height: f64::from(rect.bottom - rect.top),
            },
            maximized: is_zoomed(self.hwnd) || state.pending_maximize.get(),
        })
    }
}
