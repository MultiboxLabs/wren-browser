// Popup window procedure, mouse/hover/scroll/animation handlers, and
// thread-scoped Win32 hooks (`WH_MOUSE`, `WH_KEYBOARD`, `WH_CALLWNDPROC`) for
// native Windows context menus.

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, ClientToScreen, EndPaint, InvalidateRect, PAINTSTRUCT, RDW_INVALIDATE,
    RDW_UPDATENOW, RedrawWindow,
};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VK_CONTROL, VK_DOWN, VK_END,
    VK_ESCAPE, VK_HOME, VK_LEFT, VK_MENU, VK_RETURN, VK_RIGHT, VK_SPACE, VK_TAB, VK_UP,
};
use windows::Win32::UI::WindowsAndMessaging::*;

use super::entries::{Choice, ContextMenuEntry};
use super::layout::{ROW_HEIGHT, moving_toward_submenu};
use super::popup::initial_open_bounds;
use super::render::PaintState;
use super::{
    ACTIVE, OPEN_ANIM_DURATION_MS, OPEN_ANIM_TIMER, SUBMENU_CLOSE_DELAY_MS, SUBMENU_CLOSE_TIMER,
    SUBMENU_OPEN_DELAY_MS, SUBMENU_OPEN_TIMER, close_submenus_after, finish_session,
    first_selectable, is_enabled_submenu, is_menu_hwnd, is_selectable, last_selectable,
    next_matching_letter, open_submenu_at, panel_index_of, step_selectable,
};

pub(super) struct Hooks {
    mouse: HHOOK,
    keyboard: HHOOK,
    call_wnd_proc: HHOOK,
}

pub(super) fn install_hooks() -> Hooks {
    let tid = unsafe { GetCurrentThreadId() };
    let mouse = unsafe { SetWindowsHookExW(WH_MOUSE, Some(mouse_hook_proc), None, tid) }
        .unwrap_or_default();
    let keyboard = unsafe { SetWindowsHookExW(WH_KEYBOARD, Some(keyboard_hook_proc), None, tid) }
        .unwrap_or_default();
    let call_wnd_proc =
        unsafe { SetWindowsHookExW(WH_CALLWNDPROC, Some(call_wnd_proc_hook), None, tid) }
            .unwrap_or_default();
    Hooks {
        mouse,
        keyboard,
        call_wnd_proc,
    }
}

pub(super) fn uninstall_hooks(hooks: &Hooks) {
    unsafe {
        if !hooks.mouse.is_invalid() {
            let _ = UnhookWindowsHookEx(hooks.mouse);
        }
        if !hooks.keyboard.is_invalid() {
            let _ = UnhookWindowsHookEx(hooks.keyboard);
        }
        if !hooks.call_wnd_proc.is_invalid() {
            let _ = UnhookWindowsHookEx(hooks.call_wnd_proc);
        }
    }
}

// --- Window procedure for each popup panel ----------------------------------

pub(super) unsafe extern "system" fn menu_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_ERASEBKGND => LRESULT(1),
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_PAINT => {
            handle_paint(hwnd);
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xffff) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
            handle_mouse_move(hwnd, x, y);
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            handle_mouse_leave(hwnd);
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
            handle_left_down(hwnd, y);
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            let y = ((lparam.0 >> 16) & 0xffff) as i16 as i32;
            handle_left_up(hwnd, y);
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam.0 >> 16) & 0xffff) as i16;
            handle_mouse_wheel(hwnd, delta);
            LRESULT(0)
        }
        WM_TIMER => {
            handle_timer(hwnd, wparam.0);
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

fn handle_paint(hwnd: HWND) {
    let mut ps = PAINTSTRUCT::default();
    let hdc = unsafe { BeginPaint(hwnd, &mut ps) };
    if hdc.is_invalid() {
        return;
    }
    let mut client = RECT::default();
    let _ = unsafe { GetClientRect(hwnd, &mut client) };
    let width_px = client.right - client.left;
    let height_px = client.bottom - client.top;

    ACTIVE.with(|cell| {
        let Ok(guard) = cell.try_borrow() else {
            return;
        };
        let Some(session) = guard.as_ref() else {
            return;
        };
        let Some(depth) = panel_index_of(session, hwnd) else {
            return;
        };
        let panel = &session.panels[depth];
        let is_deepest = depth + 1 == session.panels.len();
        let state = PaintState {
            entries: &panel.entries,
            layout: &panel.layout,
            palette: session.palette,
            acrylic: panel.acrylic,
            dpi: panel.dpi,
            scroll_y: panel.scroll_y,
            active_index: panel.active_index,
            pressed_index: panel.pressed_index,
            open_submenu_index: panel.open_submenu_index,
            keyboard_focus: session.keyboard_focus && is_deepest,
            open_progress: panel.open_progress,
            opened_upward: panel.opened_upward,
        };
        session.renderer.paint(hdc, width_px, height_px, &state);
    });

    unsafe {
        let _ = EndPaint(hwnd, &ps);
    }
}

fn handle_mouse_move(hwnd: HWND, client_x: i32, client_y: i32) {
    let mut screen_pt = POINT {
        x: client_x,
        y: client_y,
    };
    let _ = unsafe { ClientToScreen(hwnd, &mut screen_pt) };

    enum Action {
        None,
        CloseChildrenNow(usize),
        ScheduleClose(HWND),
        ScheduleOpen(HWND),
        CancelTimers(HWND),
    }

    let (need_track, parent_to_cancel, action, repaint) = ACTIVE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(session) = guard.as_mut() else {
            return (false, None, Action::None, false);
        };
        // Ignore synthetic mouse-move events at the exact same screen pixel so
        // keyboard navigation is not overridden while the cursor is stationary.
        if session.last_mouse_screen == Some(screen_pt) {
            return (false, None, Action::None, false);
        }
        let prev_screen = session.last_mouse_screen.replace(screen_pt);
        session.keyboard_focus = false;

        let Some(depth) = panel_index_of(session, hwnd) else {
            return (false, None, Action::None, false);
        };

        // Entering a child submenu cancels any pending close timer on its parent.
        let parent_to_cancel = (depth > 0).then(|| session.panels[depth - 1].hwnd);

        let child_rect = session.panels.get(depth + 1).map(|child| {
            let mut r = RECT::default();
            let _ = unsafe { GetWindowRect(child.hwnd, &mut r) };
            r
        });

        let panel = &mut session.panels[depth];
        let need_track = !panel.tracking_mouse;
        panel.tracking_mouse = true;

        let scale = panel.dpi as f32 / 96.0;
        let y_dip = client_y as f32 / scale;
        let hit = panel
            .layout
            .hit_test(y_dip, panel.scroll_y)
            .filter(|&i| is_selectable(&panel.entries, i));

        let prev_active = panel.active_index;
        let mut repaint = false;
        let action;

        // If moving diagonally toward an open child submenu, keep the child open
        // briefly so the user can steer smoothly across neighbouring parent rows.
        if let (Some(prev), Some(rect)) = (prev_screen, child_rect)
            && hit != panel.open_submenu_index
            && moving_toward_submenu(prev, screen_pt, rect)
        {
            return (
                need_track,
                parent_to_cancel,
                Action::ScheduleClose(hwnd),
                false,
            );
        }

        if prev_active != hit {
            panel.active_index = hit;
            repaint = true;
        }

        if let Some(idx) = hit {
            if is_enabled_submenu(&panel.entries, idx) {
                if panel.open_submenu_index == Some(idx) {
                    panel.pending_submenu_index = None;
                    action = Action::CancelTimers(hwnd);
                } else {
                    panel.pending_submenu_index = Some(idx);
                    action = Action::ScheduleOpen(hwnd);
                }
            } else {
                panel.pending_submenu_index = None;
                if panel.open_submenu_index.is_some() {
                    action = Action::CloseChildrenNow(depth);
                } else {
                    action = Action::CancelTimers(hwnd);
                }
            }
        } else {
            panel.pending_submenu_index = None;
            action = Action::CancelTimers(hwnd);
        }

        (need_track, parent_to_cancel, action, repaint)
    });

    if need_track {
        let mut tme = TRACKMOUSEEVENT {
            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
            dwFlags: TME_LEAVE,
            hwndTrack: hwnd,
            dwHoverTime: 0,
        };
        let _ = unsafe { TrackMouseEvent(&mut tme) };
    }
    if let Some(parent_hwnd) = parent_to_cancel {
        unsafe {
            let _ = KillTimer(Some(parent_hwnd), SUBMENU_CLOSE_TIMER);
        }
    }
    if repaint {
        unsafe {
            let _ = InvalidateRect(Some(hwnd), None, false);
        }
    }

    match action {
        Action::None => {}
        Action::CloseChildrenNow(depth) => close_submenus_after(depth),
        Action::ScheduleClose(target) => unsafe {
            let _ = SetTimer(
                Some(target),
                SUBMENU_CLOSE_TIMER,
                SUBMENU_CLOSE_DELAY_MS,
                None,
            );
        },
        Action::ScheduleOpen(target) => unsafe {
            let _ = KillTimer(Some(target), SUBMENU_CLOSE_TIMER);
            let _ = SetTimer(
                Some(target),
                SUBMENU_OPEN_TIMER,
                SUBMENU_OPEN_DELAY_MS,
                None,
            );
        },
        Action::CancelTimers(target) => unsafe {
            let _ = KillTimer(Some(target), SUBMENU_OPEN_TIMER);
            let _ = KillTimer(Some(target), SUBMENU_CLOSE_TIMER);
        },
    }
}

fn handle_mouse_leave(hwnd: HWND) {
    let repaint = ACTIVE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(session) = guard.as_mut() else {
            return false;
        };
        let Some(depth) = panel_index_of(session, hwnd) else {
            return false;
        };
        let panel = &mut session.panels[depth];
        panel.tracking_mouse = false;
        panel.pressed_index = None;
        panel.pending_submenu_index = None;
        let next_active = panel.open_submenu_index;
        let changed = panel.active_index != next_active;
        panel.active_index = next_active;
        changed
    });
    unsafe {
        let _ = KillTimer(Some(hwnd), SUBMENU_OPEN_TIMER);
    }
    if repaint {
        unsafe {
            let _ = InvalidateRect(Some(hwnd), None, false);
        }
    }
}

fn handle_left_down(hwnd: HWND, client_y: i32) {
    let open_sub = ACTIVE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let session = guard.as_mut()?;
        let depth = panel_index_of(session, hwnd)?;
        let panel = &mut session.panels[depth];
        let scale = panel.dpi as f32 / 96.0;
        let hit = panel
            .layout
            .hit_test(client_y as f32 / scale, panel.scroll_y)
            .filter(|&i| is_selectable(&panel.entries, i));
        panel.active_index = hit;
        panel.pressed_index = hit;
        let sub = hit.filter(|&i| is_enabled_submenu(&panel.entries, i));
        Some((depth, sub))
    });
    unsafe {
        let _ = InvalidateRect(Some(hwnd), None, false);
    }
    if let Some((depth, Some(row))) = open_sub {
        open_submenu_at(depth, row, false);
    }
}

fn handle_left_up(hwnd: HWND, client_y: i32) {
    let chosen = ACTIVE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let session = guard.as_mut()?;
        let depth = panel_index_of(session, hwnd)?;
        let panel = &mut session.panels[depth];
        let pressed = panel.pressed_index.take();
        let scale = panel.dpi as f32 / 96.0;
        let hit = panel
            .layout
            .hit_test(client_y as f32 / scale, panel.scroll_y)
            .filter(|&i| is_selectable(&panel.entries, i));
        if hit.is_some() && hit == pressed {
            match panel.entries.get(hit?) {
                Some(ContextMenuEntry::Item {
                    choice,
                    enabled: true,
                    ..
                }) => return Some(choice.clone()),
                _ => return None,
            }
        }
        None
    });

    if let Some(choice) = chosen {
        finish_session(Some(choice));
    } else {
        unsafe {
            let _ = InvalidateRect(Some(hwnd), None, false);
        }
    }
}

fn handle_mouse_wheel(hwnd: HWND, delta: i16) {
    let repaint = ACTIVE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(session) = guard.as_mut() else {
            return false;
        };
        let Some(depth) = panel_index_of(session, hwnd) else {
            return false;
        };
        let panel = &mut session.panels[depth];
        if !panel.layout.scrollable {
            return false;
        }
        let step = (f32::from(delta) / 120.0) * ROW_HEIGHT * 2.0;
        let next = (panel.scroll_y - step).clamp(0.0, panel.layout.max_scroll());
        if (next - panel.scroll_y).abs() < 0.5 {
            return false;
        }
        panel.scroll_y = next;
        true
    });
    if repaint {
        unsafe {
            let _ = InvalidateRect(Some(hwnd), None, false);
        }
    }
}

fn handle_timer(hwnd: HWND, timer_id: usize) {
    if timer_id == OPEN_ANIM_TIMER {
        tick_open_animation(hwnd);
        return;
    }

    unsafe {
        let _ = KillTimer(Some(hwnd), timer_id);
    }
    match timer_id {
        SUBMENU_OPEN_TIMER => {
            let pending = ACTIVE.with(|cell| {
                let mut guard = cell.borrow_mut();
                let session = guard.as_mut()?;
                let depth = panel_index_of(session, hwnd)?;
                let row = session.panels[depth].pending_submenu_index.take()?;
                Some((depth, row))
            });
            if let Some((depth, row)) = pending {
                open_submenu_at(depth, row, false);
            }
        }
        SUBMENU_CLOSE_TIMER => {
            let depth = ACTIVE.with(|cell| {
                let guard = cell.borrow();
                let session = guard.as_ref()?;
                panel_index_of(session, hwnd)
            });
            if let Some(depth) = depth {
                close_submenus_after(depth);
            }
        }
        _ => {}
    }
}

fn tick_open_animation(hwnd: HWND) {
    let step = ACTIVE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let session = guard.as_mut()?;
        let depth = panel_index_of(session, hwnd)?;
        let panel = &mut session.panels[depth];
        let Some(started) = panel.open_started else {
            panel.open_progress = 1.0;
            return Some((true, None));
        };
        let linear =
            (started.elapsed().as_secs_f32() * 1000.0 / OPEN_ANIM_DURATION_MS).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - linear).powi(3);
        panel.open_progress = eased;

        let full_h = panel.final_rect.bottom - panel.final_rect.top;
        let full_w = panel.final_rect.right - panel.final_rect.left;
        let (_, start_h) = initial_open_bounds(panel.final_rect, panel.opened_upward, true);
        let target_h = if linear >= 1.0 {
            full_h
        } else {
            (start_h as f32 + (full_h - start_h) as f32 * eased).round() as i32
        };
        let resize = if target_h != panel.current_height_px {
            panel.current_height_px = target_h;
            let target_y = if panel.opened_upward {
                panel.final_rect.bottom - target_h
            } else {
                panel.final_rect.top
            };
            Some((panel.final_rect.left, target_y, full_w, target_h))
        } else {
            None
        };

        let done = linear >= 1.0;
        if done {
            panel.open_started = None;
            panel.open_progress = 1.0;
        }
        Some((done, resize))
    });

    let Some((done, resize)) = step else {
        unsafe {
            let _ = KillTimer(Some(hwnd), OPEN_ANIM_TIMER);
        }
        return;
    };
    if done {
        unsafe {
            let _ = KillTimer(Some(hwnd), OPEN_ANIM_TIMER);
        }
    }
    if let Some((x, y, w, h)) = resize {
        unsafe {
            let _ = SetWindowPos(
                hwnd,
                None,
                x,
                y,
                w,
                h,
                SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOREDRAW,
            );
        }
    }
    unsafe {
        let _ = RedrawWindow(Some(hwnd), None, None, RDW_INVALIDATE | RDW_UPDATENOW);
    }
}

// --- Thread-scoped hooks (keyboard navigation, outside clicks, owner moves) -

unsafe extern "system" fn mouse_hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 && lparam.0 != 0 {
        let info = unsafe { &*(lparam.0 as *const MOUSEHOOKSTRUCT) };
        let msg = wparam.0 as u32;
        if !is_menu_hwnd(info.hwnd) {
            match msg {
                WM_LBUTTONDOWN | WM_MBUTTONDOWN => {
                    finish_session(None);
                    return LRESULT(1);
                }
                WM_RBUTTONDOWN | WM_NCLBUTTONDOWN | WM_NCRBUTTONDOWN | WM_NCMBUTTONDOWN
                | WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
                    finish_session(None);
                }
                _ => {}
            }
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

unsafe extern "system" fn keyboard_hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let is_key_up = (lparam.0 & (1isize << 31)) != 0;
        if !is_key_up && handle_key_down(wparam.0 as u16) {
            return LRESULT(1);
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

fn handle_key_down(vk: u16) -> bool {
    enum KeyAction {
        Unhandled,
        Handled,
        DismissAll,
        CloseDeepestSubmenu(usize),
        OpenSubmenu(usize, usize),
        Activate(Choice),
    }

    let ctrl_down = unsafe { GetKeyState(i32::from(VK_CONTROL.0)) } < 0;
    let alt_down = unsafe { GetKeyState(i32::from(VK_MENU.0)) } < 0;

    let action = ACTIVE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some(session) = guard.as_mut() else {
            return KeyAction::Unhandled;
        };
        let depth = session.panels.len().saturating_sub(1);
        let panel = &mut session.panels[depth];
        let hwnd = panel.hwnd;
        let current = panel.active_index;

        let mut select = |next: Option<usize>| -> KeyAction {
            if let Some(idx) = next {
                panel.active_index = Some(idx);
                panel.scroll_y = panel.layout.scroll_into_view(idx, panel.scroll_y);
                session.keyboard_focus = true;
                unsafe {
                    let _ = InvalidateRect(Some(hwnd), None, false);
                }
            }
            KeyAction::Handled
        };

        match vk {
            x if x == VK_ESCAPE.0 => {
                if depth > 0 {
                    KeyAction::CloseDeepestSubmenu(depth - 1)
                } else {
                    KeyAction::DismissAll
                }
            }
            x if x == VK_MENU.0 || x == VK_TAB.0 => KeyAction::DismissAll,
            x if x == VK_DOWN.0 => select(step_selectable(&panel.entries, current, 1)),
            x if x == VK_UP.0 => select(step_selectable(&panel.entries, current, -1)),
            x if x == VK_HOME.0 => select(first_selectable(&panel.entries)),
            x if x == VK_END.0 => select(last_selectable(&panel.entries)),
            x if x == VK_RIGHT.0 => {
                if let Some(idx) = current
                    && is_enabled_submenu(&panel.entries, idx)
                {
                    KeyAction::OpenSubmenu(depth, idx)
                } else {
                    KeyAction::Handled
                }
            }
            x if x == VK_LEFT.0 => {
                if depth > 0 {
                    KeyAction::CloseDeepestSubmenu(depth - 1)
                } else {
                    KeyAction::Handled
                }
            }
            x if x == VK_RETURN.0 || x == VK_SPACE.0 => {
                let Some(idx) = current else {
                    return KeyAction::Handled;
                };
                match panel.entries.get(idx) {
                    Some(ContextMenuEntry::Item {
                        choice,
                        enabled: true,
                        ..
                    }) => KeyAction::Activate(choice.clone()),
                    Some(ContextMenuEntry::Submenu {
                        enabled: true,
                        items,
                        ..
                    }) if !items.is_empty() => KeyAction::OpenSubmenu(depth, idx),
                    _ => KeyAction::Handled,
                }
            }
            // First-letter mnemonic jump (A-Z, 0-9 without Ctrl/Alt).
            0x41..=0x5A | 0x30..=0x39 if !ctrl_down && !alt_down => {
                let ch = char::from(vk as u8);
                select(next_matching_letter(&panel.entries, current, ch))
            }
            // Swallow all other keys while a menu is open so editing keys and
            // shortcuts (Backspace, Delete, Ctrl+V, Ctrl+W) do not leak to the
            // page behind it.
            _ => KeyAction::Handled,
        }
    });

    match action {
        KeyAction::Unhandled => false,
        KeyAction::Handled => true,
        KeyAction::DismissAll => {
            finish_session(None);
            true
        }
        KeyAction::CloseDeepestSubmenu(parent_depth) => {
            close_submenus_after(parent_depth);
            ACTIVE.with(|cell| {
                if let Some(session) = cell.borrow_mut().as_mut() {
                    session.keyboard_focus = true;
                    if let Some(parent) = session.panels.get(parent_depth) {
                        unsafe {
                            let _ = InvalidateRect(Some(parent.hwnd), None, false);
                        }
                    }
                }
            });
            true
        }
        KeyAction::OpenSubmenu(depth, row) => {
            open_submenu_at(depth, row, true);
            true
        }
        KeyAction::Activate(choice) => {
            finish_session(Some(choice));
            true
        }
    }
}

unsafe extern "system" fn call_wnd_proc_hook(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 && lparam.0 != 0 {
        let cwp = unsafe { &*(lparam.0 as *const CWPSTRUCT) };
        let should_dismiss = ACTIVE.with(|cell| {
            let Ok(guard) = cell.try_borrow() else {
                return false;
            };
            let Some(session) = guard.as_ref() else {
                return false;
            };
            if cwp.message == WM_ACTIVATEAPP && cwp.wParam.0 == 0 {
                return true;
            }
            if cwp.hwnd == session.owner {
                return match cwp.message {
                    WM_ACTIVATE => (cwp.wParam.0 & 0xffff) == WA_INACTIVE as usize,
                    WM_MOVE | WM_SIZE | WM_ENTERSIZEMOVE | WM_CANCELMODE | WM_SYSCOMMAND
                    | WM_DESTROY => true,
                    _ => false,
                };
            }
            false
        });
        if should_dismiss {
            finish_session(None);
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}
