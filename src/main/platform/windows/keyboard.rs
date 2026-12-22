// Windows' side of platform/keyboard.rs: a main-thread WH_KEYBOARD hook sees
// Escape and the release of a modifier before Chromium, a page, or Wren
// Runtime's own shortcut watch does.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    VIRTUAL_KEY, VK_CONTROL, VK_ESCAPE, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_MENU, VK_RCONTROL,
    VK_RMENU, VK_RSHIFT, VK_SHIFT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, HC_ACTION, HHOOK, SetWindowsHookExW, UnhookWindowsHookEx, WH_KEYBOARD,
};

use wren::ShortcutModifiers;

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

fn key_from_event(vk: VIRTUAL_KEY, key_up: bool) -> Option<Key> {
    if !key_up {
        return (vk == VK_ESCAPE).then_some(Key::Escape);
    }
    let modifier = match vk {
        VK_CONTROL | VK_LCONTROL | VK_RCONTROL => ShortcutModifiers::PRIMARY,
        VK_MENU | VK_LMENU | VK_RMENU => ShortcutModifiers::ALT,
        VK_SHIFT | VK_LSHIFT | VK_RSHIFT => ShortcutModifiers::SHIFT,
        _ => return None,
    };
    Some(Key::NotHeld(modifier))
}

unsafe extern "system" fn keyboard_procedure(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let key_up = (lparam.0 as usize & (1 << 31)) != 0;
        let vk = VIRTUAL_KEY(wparam.0 as u16);
        if let Some(key) = key_from_event(vk, key_up) {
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
            if taken && !matches!(key, Key::NotHeld(_)) {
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
    fn maps_escape_and_modifiers_let_go() {
        assert_eq!(key_from_event(VK_ESCAPE, false), Some(Key::Escape));
        assert_eq!(key_from_event(VK_ESCAPE, true), None);
        for (vk, modifier) in [
            (VK_CONTROL, ShortcutModifiers::PRIMARY),
            (VK_MENU, ShortcutModifiers::ALT),
            (VK_SHIFT, ShortcutModifiers::SHIFT),
        ] {
            assert_eq!(key_from_event(vk, true), Some(Key::NotHeld(modifier)));
            assert_eq!(key_from_event(vk, false), None);
        }
    }

    #[test]
    fn installs_and_removes_hook() {
        let watch = KeyWatch::new(|_| false).expect("installs WH_KEYBOARD hook");
        drop(watch);
    }
}
