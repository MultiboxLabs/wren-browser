// The messages a window and its content area answer: the custom title bar
// (WM_NCCALCSIZE), sizing and its limits, activation, DPI changes, the
// accent colour, painting the backdrop, and closing.

use super::*;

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

pub(super) unsafe extern "system" fn window_procedure(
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

pub(super) unsafe extern "system" fn content_procedure(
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
