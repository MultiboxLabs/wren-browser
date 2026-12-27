// What the mouse does over a menu's panels.

use windows::Win32::Foundation::{HWND, POINT};
use windows::Win32::Graphics::Gdi::ClientToScreen;

use super::entries::RowKind;
use super::placement::moving_toward_submenu;
use super::popup::{self, Timer};
use super::selection::{self, Hover};
use super::session::{self, Session};

/// The pointer moved, to `x` and `y` in the window's pixels.
pub(super) fn moved(hwnd: HWND, x: i32, y: i32) {
    let mut pointer = POINT { x, y };
    let _ = unsafe { ClientToScreen(hwnd, &mut pointer) };
    let left = session::with(|session| hover(session, hwnd, pointer, y));
    if let Some(depth) = left.flatten() {
        session::close_submenus(depth);
    }
}

// Follows the pointer to the row at `y`. Answers how deep the panel is, if its
// submenus are to close.
fn hover(session: &mut Session, hwnd: HWND, pointer: POINT, y: i32) -> Option<usize> {
    // Windows says the pointer moved as a panel comes under it, too. Where it is
    // still, it does not take the active row from the keyboard.
    if session.last_pointer == Some(pointer) {
        return None;
    }
    let before = session.last_pointer.replace(pointer);
    session.keyboard_focus = false;
    let depth = session.depth_of(hwnd)?;

    // It got to the submenu, which stays open.
    if let Some(parent) = depth.checked_sub(1) {
        popup::stop_timer(session.panels[parent].popup.hwnd, Timer::CloseSubmenu);
    }
    let submenu = session
        .panels
        .get(depth + 1)
        .map(|panel| popup::bounds(panel.popup.hwnd));

    let panel = &mut session.panels[depth];
    if !std::mem::replace(&mut panel.hears_leave, true) {
        popup::hear_leave(hwnd);
    }
    let row = panel.row_at(y);

    // On its way to the open submenu, it may cross other rows. The submenu
    // stays a while, for it to get there.
    if let (Some(before), Some(submenu)) = (before, submenu)
        && row != panel.selection.open
        && moving_toward_submenu(before, pointer, submenu)
    {
        popup::start_timer(hwnd, Timer::CloseSubmenu);
        return None;
    }

    if panel.selection.active != row {
        popup::invalidate(hwnd);
    }
    match panel.selection.hover(&panel.entries, row) {
        Hover::OpenSoon => {
            popup::stop_timer(hwnd, Timer::CloseSubmenu);
            popup::start_timer(hwnd, Timer::OpenSubmenu);
        }
        Hover::Stay => {
            popup::stop_timer(hwnd, Timer::OpenSubmenu);
            popup::stop_timer(hwnd, Timer::CloseSubmenu);
        }
        Hover::Close => return Some(depth),
    }
    None
}

/// The pointer left the window.
pub(super) fn left(hwnd: HWND) {
    popup::stop_timer(hwnd, Timer::OpenSubmenu);
    session::with(|session| {
        let Some(panel) = session.panel_of(hwnd) else {
            return;
        };
        panel.hears_leave = false;
        let active = panel.selection.active;
        panel.selection.leave();
        if panel.selection.active != active {
            popup::invalidate(hwnd);
        }
    });
}

/// The left button went down, at `y`. A submenu opens at once.
pub(super) fn pressed(hwnd: HWND, y: i32) {
    popup::invalidate(hwnd);
    let submenu = session::with(|session| {
        let depth = session.depth_of(hwnd)?;
        let panel = &mut session.panels[depth];
        let row = panel.row_at(y);
        panel.selection.active = row;
        panel.selection.pressed = row;
        let index = row.filter(|&index| selection::submenu(&panel.entries, index).is_some())?;
        Some((depth, index))
    });
    if let Some((depth, index)) = submenu.flatten() {
        session::open_submenu(depth, index, false);
    }
}

/// The left button went up, at `y`: chooses the command it went down on.
pub(super) fn released(hwnd: HWND, y: i32) {
    popup::invalidate(hwnd);
    let choice = session::with(|session| {
        let panel = session.panel_of(hwnd)?;
        let pressed = panel.selection.pressed.take()?;
        let row = panel.row_at(y).filter(|&index| index == pressed)?;
        match &selection::enabled(&panel.entries, row)?.kind {
            RowKind::Command { choice, .. } => Some(choice.clone()),
            RowKind::Submenu(_) => None,
        }
    });
    if let Some(choice) = choice.flatten() {
        session::finish(Some(choice));
    }
}

/// The wheel turned by `notches`, up if positive.
pub(super) fn scrolled(hwnd: HWND, notches: f32) {
    session::with(|session| {
        if let Some(panel) = session.panel_of(hwnd) {
            panel.scroll(notches);
        }
    });
}
