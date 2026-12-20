// Windows' side of platform/keyboard.rs: a main-thread WH_KEYBOARD hook sees
// Ctrl+Tab, Ctrl+Shift+Tab, Escape and Ctrl release before Chromium, a page,
// or Wren Runtime's own shortcut watch does.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, VIRTUAL_KEY, VK_CONTROL, VK_ESCAPE, VK_LCONTROL, VK_LWIN, VK_MENU, VK_RCONTROL,
    VK_RWIN, VK_SHIFT, VK_TAB,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, HC_ACTION, HHOOK, SetWindowsHookExW, UnhookWindowsHookEx, WH_KEYBOARD,
};

use crate::platform::Key;

type TakeCallback = Rc<dyn Fn(Key) -> bool>;

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

thread_local! {
    static HOOK: Cell<HHOOK> = const { Cell::new(HHOOK(std::ptr::null_mut())) };
    static WATCHES: RefCell<Vec<(u64, TakeCallback)>> = const { RefCell::new(Vec::new()) };
}

pub struct KeyWatch {
    id: u64,
}

impl KeyWatch {
    pub fn new(take: impl Fn(Key) -> bool + 'static) -> Option<KeyWatch> {
        let needs_hook = WATCHES.with(|list| list.borrow().is_empty());
        if needs_hook {
            let thread_id = unsafe { GetCurrentThreadId() };
            let hook = unsafe {
                SetWindowsHookExW(WH_KEYBOARD, Some(keyboard_procedure), None, thread_id)
            }
            .ok()?;
            HOOK.with(|slot| slot.set(hook));
        }
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        WATCHES.with(|list| list.borrow_mut().push((id, Rc::new(take))));
        Some(KeyWatch { id })
    }
}

impl Drop for KeyWatch {
    fn drop(&mut self) {
        let empty = WATCHES.with(|list| {
            let mut list = list.borrow_mut();
            list.retain(|(id, _)| *id != self.id);
            list.is_empty()
        });
        if empty {
            let hook = HOOK.with(|slot| slot.replace(HHOOK(std::ptr::null_mut())));
            if !hook.is_invalid() {
                let _ = unsafe { UnhookWindowsHookEx(hook) };
            }
        }
    }
}

fn key_from_event(
    vk: VIRTUAL_KEY,
    key_up: bool,
    control: bool,
    shift: bool,
    alt: bool,
    meta: bool,
) -> Option<Key> {
    if key_up {
        return matches!(vk, VK_CONTROL | VK_LCONTROL | VK_RCONTROL).then_some(Key::ControlUp);
    }
    match vk {
        // Not with Alt or Win as well, which are other shortcuts.
        VK_TAB if control && !alt && !meta => Some(Key::ControlTab { back: shift }),
        VK_ESCAPE => Some(Key::Escape),
        _ => None,
    }
}

unsafe extern "system" fn keyboard_procedure(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let key_up = (lparam.0 as usize & (1 << 31)) != 0;
        let vk = VIRTUAL_KEY(wparam.0 as u16);
        let pressed = |key: VIRTUAL_KEY| unsafe { GetKeyState(i32::from(key.0)) } < 0;
        let key = key_from_event(
            vk,
            key_up,
            pressed(VK_CONTROL),
            pressed(VK_SHIFT),
            pressed(VK_MENU),
            pressed(VK_LWIN) || pressed(VK_RWIN),
        );
        if let Some(key) = key {
            let watches: Vec<TakeCallback> = WATCHES.with(|list| {
                list.borrow()
                    .iter()
                    .map(|(_, callback)| callback.clone())
                    .collect()
            });
            let mut taken = false;
            for take in watches {
                if take(key) {
                    taken = true;
                    break;
                }
            }
            if taken && key != Key::ControlUp {
                return LRESULT(1);
            }
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_tab_switcher_keys() {
        assert_eq!(
            key_from_event(VK_TAB, false, true, false, false, false),
            Some(Key::ControlTab { back: false })
        );
        assert_eq!(
            key_from_event(VK_TAB, false, true, true, false, false),
            Some(Key::ControlTab { back: true })
        );
        assert_eq!(
            key_from_event(VK_TAB, false, true, false, true, false),
            None
        );
        assert_eq!(
            key_from_event(VK_TAB, false, true, false, false, true),
            None
        );
        assert_eq!(
            key_from_event(VK_TAB, false, false, false, false, false),
            None
        );
        assert_eq!(
            key_from_event(VK_ESCAPE, false, false, false, false, false),
            Some(Key::Escape)
        );
        assert_eq!(
            key_from_event(VK_ESCAPE, true, false, false, false, false),
            None
        );
        assert_eq!(
            key_from_event(VK_CONTROL, true, false, false, false, false),
            Some(Key::ControlUp)
        );
        assert_eq!(
            key_from_event(VK_CONTROL, false, true, false, false, false),
            None
        );
    }

    #[test]
    fn installs_and_removes_hook() {
        let watch = KeyWatch::new(|_| false).expect("installs WH_KEYBOARD hook");
        drop(watch);
    }
}
