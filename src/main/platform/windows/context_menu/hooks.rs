// What the menu hears of the rest of the app while it is open, by hooks on this
// thread: the keys, which go to the page's window, and what closes it, such as a
// click elsewhere or its owner's moving or losing the front.

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY;
use windows::Win32::UI::WindowsAndMessaging::*;

use super::{keyboard, session};

/// The menu's hooks, which go with it.
pub(super) struct Hooks([HHOOK; 3]);

impl Hooks {
    pub fn install() -> Hooks {
        let thread = unsafe { GetCurrentThreadId() };
        let hook = |id, procedure| {
            unsafe { SetWindowsHookExW(id, Some(procedure), None, thread) }.unwrap_or_default()
        };
        Hooks([
            hook(WH_MOUSE, mouse_procedure),
            hook(WH_KEYBOARD, keyboard_procedure),
            hook(WH_CALLWNDPROC, message_procedure),
        ])
    }
}

impl Drop for Hooks {
    fn drop(&mut self) {
        for hook in self.0.into_iter().filter(|hook| !hook.is_invalid()) {
            let _ = unsafe { UnhookWindowsHookEx(hook) };
        }
    }
}

const TAKEN: LRESULT = LRESULT(1);

// A click or a turn of the wheel outside the menu closes it. A left or middle
// click does no more than that, and any other goes on to what is under it.
unsafe extern "system" fn mouse_procedure(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 && lparam.0 != 0 {
        // SAFETY: Windows passes a `WH_MOUSE` hook one, which lasts the call.
        let hwnd = unsafe { &*(lparam.0 as *const MOUSEHOOKSTRUCT) }.hwnd;
        let on_menu = || session::peek(|session| session.depth_of(hwnd).is_some()) == Some(true);
        match wparam.0 as u32 {
            WM_LBUTTONDOWN | WM_MBUTTONDOWN if !on_menu() => {
                session::finish(None);
                return TAKEN;
            }
            WM_RBUTTONDOWN | WM_NCLBUTTONDOWN | WM_NCRBUTTONDOWN | WM_NCMBUTTONDOWN
            | WM_MOUSEWHEEL | WM_MOUSEHWHEEL
                if !on_menu() =>
            {
                session::finish(None);
            }
            _ => {}
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

unsafe extern "system" fn keyboard_procedure(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let goes_up = lparam.0 & (1 << 31) != 0;
    if code == HC_ACTION as i32 && !goes_up && keyboard::pressed(VIRTUAL_KEY(wparam.0 as u16)) {
        return TAKEN;
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

unsafe extern "system" fn message_procedure(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 && lparam.0 != 0 {
        // SAFETY: Windows passes a `WH_CALLWNDPROC` hook one, which lasts the
        // call.
        let sent = unsafe { &*(lparam.0 as *const CWPSTRUCT) };
        if session::peek(|session| closes(sent, sent.hwnd == session.owner)) == Some(true) {
            session::finish(None);
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

// Whether the message closes the menu: the app or the menu's owner is no longer
// in front, or the owner moves, or goes.
fn closes(sent: &CWPSTRUCT, to_owner: bool) -> bool {
    match sent.message {
        WM_ACTIVATEAPP => sent.wParam.0 == 0,
        WM_ACTIVATE => to_owner && sent.wParam.0 & 0xffff == WA_INACTIVE as usize,
        WM_MOVE | WM_SIZE | WM_ENTERSIZEMOVE | WM_CANCELMODE | WM_SYSCOMMAND | WM_DESTROY => {
            to_owner
        }
        _ => false,
    }
}
