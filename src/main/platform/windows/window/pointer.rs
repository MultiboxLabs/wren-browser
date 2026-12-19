// Cursor queries and active-only pointer watching on Windows.
//
// Floating sidebar hover reveal and tab dragging need pointer coordinates even
// beyond the window's edges (negative X), without installing a global mouse
// hook. While the window is active, a ~16ms Win32 timer polls cursor position
// and mouse button state and invokes `moved` only when something changes; the
// timer stops whenever the window loses focus.

use std::rc::Rc;

use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_LBUTTON, VK_MBUTTON, VK_RBUTTON, VK_XBUTTON1, VK_XBUTTON2,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GA_ROOT, GetAncestor, GetCursorPos, KillTimer, SetTimer, WindowFromPoint,
};
use wren::MainThread;

use super::{PageWindow, State, is_active, scale_of, state, window_rect};

pub(super) const POINTER_TIMER_ID: usize = 1;
const POLL_INTERVAL_MS: u32 = 16;

pub(super) struct PointerWatch {
    moved: Rc<dyn Fn()>,
    last_cursor: Option<POINT>,
    last_pressed: bool,
    timer_active: bool,
}

fn any_mouse_button_pressed() -> bool {
    const BUTTONS: [i32; 5] = [
        VK_LBUTTON.0 as i32,
        VK_RBUTTON.0 as i32,
        VK_MBUTTON.0 as i32,
        VK_XBUTTON1.0 as i32,
        VK_XBUTTON2.0 as i32,
    ];
    BUTTONS
        .iter()
        .any(|&vk| unsafe { GetAsyncKeyState(vk) } < 0)
}

fn cursor_pos() -> Option<POINT> {
    let mut pt = POINT::default();
    unsafe { GetCursorPos(&mut pt) }.ok().map(|()| pt)
}

pub(super) fn stop_timer(hwnd: HWND, state: &State) {
    if let Some(watch) = state.pointer_watch.borrow_mut().as_mut()
        && watch.timer_active
    {
        let _ = unsafe { KillTimer(Some(hwnd), POINTER_TIMER_ID) };
        watch.timer_active = false;
    }
}

pub(super) fn on_timer(hwnd: HWND, state: &State) {
    if !is_active(hwnd) {
        stop_timer(hwnd, state);
        return;
    }
    let cursor = cursor_pos();
    let pressed = any_mouse_button_pressed();
    let moved = {
        let mut slot = state.pointer_watch.borrow_mut();
        let Some(watch) = slot.as_mut() else {
            return;
        };
        let same_cursor = match (watch.last_cursor, cursor) {
            (Some(a), Some(b)) => a.x == b.x && a.y == b.y,
            (None, None) => true,
            _ => false,
        };
        if same_cursor && watch.last_pressed == pressed {
            return;
        }
        watch.last_cursor = cursor;
        watch.last_pressed = pressed;
        watch.moved.clone()
    };
    moved();
}

fn sync_timer(hwnd: HWND, state: &State) {
    let active = is_active(hwnd);
    let moved = {
        let mut slot = state.pointer_watch.borrow_mut();
        let Some(watch) = slot.as_mut() else {
            return;
        };
        if active && !watch.timer_active {
            let _ = unsafe { SetTimer(Some(hwnd), POINTER_TIMER_ID, POLL_INTERVAL_MS, None) };
            watch.timer_active = true;
            watch.last_cursor = cursor_pos();
            watch.last_pressed = any_mouse_button_pressed();
        } else if !active && watch.timer_active {
            let _ = unsafe { KillTimer(Some(hwnd), POINTER_TIMER_ID) };
            watch.timer_active = false;
        }
        watch.moved.clone()
    };
    moved();
}

impl PageWindow {
    pub fn pointer(&self) -> Option<(f64, f64)> {
        let (x, y) = self.pointer_place()?;
        let (w, h) = self.content_size();
        ((0.0..=w).contains(&x) && (0.0..=h).contains(&y)).then_some((x, y))
    }

    pub fn pointer_place(&self) -> Option<(f64, f64)> {
        let mut pt = cursor_pos()?;
        if !unsafe { ScreenToClient(self.hwnd, &mut pt) }.as_bool() {
            return None;
        }
        let scale = scale_of(self.hwnd);
        Some((f64::from(pt.x) / scale, f64::from(pt.y) / scale))
    }

    pub fn pointer_pressed(&self) -> bool {
        any_mouse_button_pressed()
    }

    pub fn owns_pointer(&self) -> bool {
        if !self.is_active() {
            return false;
        }
        let Some(pt) = cursor_pos() else {
            return false;
        };
        let rect = window_rect(self.hwnd);
        let inside =
            (rect.left..rect.right).contains(&pt.x) && (rect.top..rect.bottom).contains(&pt.y);
        if !inside {
            return true;
        }
        let hit = unsafe { WindowFromPoint(pt) };
        if hit.is_invalid() {
            return false;
        }
        unsafe { GetAncestor(hit, GA_ROOT) == self.hwnd }
    }

    pub fn watch_pointer(&self, mt: MainThread, moved: impl Fn() + 'static) {
        let Some(state) = state(self.hwnd) else {
            return;
        };
        stop_timer(self.hwnd, &state);
        *state.pointer_watch.borrow_mut() = Some(PointerWatch {
            moved: Rc::new(moved),
            last_cursor: cursor_pos(),
            last_pressed: any_mouse_button_pressed(),
            timer_active: false,
        });
        sync_timer(self.hwnd, &state);
        let hwnd = self.hwnd;
        state.on_active.borrow_mut().push((
            mt,
            Rc::new(move || {
                if let Some(state) = super::state(hwnd) {
                    sync_timer(hwnd, &state);
                }
            }),
        ));
    }
}
