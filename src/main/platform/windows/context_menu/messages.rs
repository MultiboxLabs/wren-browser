// The window procedure of a menu's panels: it draws them, hands the mouse's
// messages to pointer.rs, and does what their timers were for.

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{BeginPaint, EndPaint, PAINTSTRUCT};
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::WindowsAndMessaging::*;

use super::popup::{self, Timer};
use super::{pointer, session};

pub(super) unsafe extern "system" fn menu_procedure(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let high = |value: usize| i32::from((value >> 16) as u16 as i16);
    let x = i32::from(lparam.0 as u16 as i16);
    let y = high(lparam.0 as usize);
    match message {
        WM_ERASEBKGND => return LRESULT(1),
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_PAINT => paint(hwnd),
        WM_MOUSEMOVE => pointer::moved(hwnd, x, y),
        WM_MOUSELEAVE => pointer::left(hwnd),
        WM_LBUTTONDOWN => pointer::pressed(hwnd, y),
        WM_LBUTTONUP => pointer::released(hwnd, y),
        WM_MOUSEWHEEL => pointer::scrolled(hwnd, high(wparam.0) as f32 / WHEEL_DELTA as f32),
        WM_TIMER => {
            if let Some(timer) = Timer::from_id(wparam.0) {
                timed(hwnd, timer);
            }
        }
        _ => return unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
    LRESULT(0)
}

fn paint(hwnd: HWND) {
    let mut ps = PAINTSTRUCT::default();
    let hdc = unsafe { BeginPaint(hwnd, &mut ps) };
    if hdc.is_invalid() {
        return;
    }
    let mut client = RECT::default();
    let _ = unsafe { GetClientRect(hwnd, &mut client) };
    session::peek(|session| {
        let Some(depth) = session.depth_of(hwnd) else {
            return;
        };
        // Only where the keyboard is, in the innermost panel.
        let keyboard_focus = session.keyboard_focus && depth + 1 == session.panels.len();
        let state = session.panels[depth].paint_state(&session.palette, keyboard_focus);
        session
            .renderer
            .paint(hdc, client.right, client.bottom, &state);
    });
    let _ = unsafe { EndPaint(hwnd, &ps) };
}

fn timed(hwnd: HWND, timer: Timer) {
    if timer == Timer::Opening {
        return step_opening(hwnd);
    }
    popup::stop_timer(hwnd, timer);
    let due = session::with(|session| {
        let depth = session.depth_of(hwnd)?;
        Some((depth, session.panels[depth].selection.pending))
    });
    let Some((depth, pending)) = due.flatten() else {
        return;
    };
    match timer {
        Timer::OpenSubmenu => {
            if let Some(index) = pending {
                session::open_submenu(depth, index, false);
            }
        }
        Timer::CloseSubmenu => session::close_submenus(depth),
        Timer::Opening => {}
    }
}

fn step_opening(hwnd: HWND) {
    let step = session::with(|session| Some(session.panel_of(hwnd)?.step_opening()));
    let Some(bounds) = step.flatten() else {
        return popup::stop_timer(hwnd, Timer::Opening);
    };
    if let Some(bounds) = bounds {
        popup::resize(hwnd, bounds);
    }
    popup::redraw(hwnd);
}
