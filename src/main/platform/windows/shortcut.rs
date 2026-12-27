// Windows' side of platform/shortcut.rs: RegisterHotKey on a hidden
// HWND_MESSAGE window dispatches global shortcuts through Chromium's main
// thread message loop, and UnregisterHotKey gives the key back on drop.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Once;
use std::sync::atomic::{AtomicI32, Ordering};

use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyboardLayout, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT,
    RegisterHotKey, UnregisterHotKey, VkKeyScanExW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, HWND_MESSAGE, RegisterClassExW, WINDOW_EX_STYLE, WINDOW_STYLE,
    WM_HOTKEY, WNDCLASSEXW,
};
use windows::core::{PCWSTR, w};
use wren::ShortcutModifiers;

const CLASS_NAME: PCWSTR = w!("WrenGlobalShortcut");

static NEXT_ID: AtomicI32 = AtomicI32::new(1);

struct Dispatcher {
    hwnd: HWND,
    callbacks: HashMap<i32, Rc<dyn Fn()>>,
}

thread_local! {
    static DISPATCHER: RefCell<Option<Dispatcher>> = const { RefCell::new(None) };
}

pub struct GlobalShortcut {
    hwnd: HWND,
    id: i32,
}

impl GlobalShortcut {
    pub fn new(
        letter: char,
        modifiers: ShortcutModifiers,
        on_press: impl Fn() + 'static,
    ) -> Option<GlobalShortcut> {
        let modifiers = win32_modifiers(modifiers);
        let vk = virtual_key(letter);
        let hwnd = dispatcher_hwnd()?;
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        unsafe { RegisterHotKey(Some(hwnd), id, modifiers, vk) }.ok()?;
        DISPATCHER.with(|slot| {
            if let Some(dispatcher) = slot.borrow_mut().as_mut() {
                dispatcher.callbacks.insert(id, Rc::new(on_press));
            }
        });
        Some(GlobalShortcut { hwnd, id })
    }
}

impl Drop for GlobalShortcut {
    fn drop(&mut self) {
        let _ = unsafe { UnregisterHotKey(Some(self.hwnd), self.id) };
        DISPATCHER.with(|slot| {
            if let Some(dispatcher) = slot.borrow_mut().as_mut() {
                dispatcher.callbacks.remove(&self.id);
            }
        });
    }
}

// RegisterHotKey's modifiers for `held`. On Windows both PRIMARY and CONTROL
// map to MOD_CONTROL.
fn win32_modifiers(held: ShortcutModifiers) -> HOT_KEY_MODIFIERS {
    let mut modifiers = MOD_NOREPEAT;
    if held.contains(ShortcutModifiers::PRIMARY) || held.contains(ShortcutModifiers::CONTROL) {
        modifiers |= MOD_CONTROL;
    }
    if held.contains(ShortcutModifiers::SHIFT) {
        modifiers |= MOD_SHIFT;
    }
    if held.contains(ShortcutModifiers::ALT) {
        modifiers |= MOD_ALT;
    }
    modifiers
}

// The virtual key that types `letter` in the current keyboard layout, or
// `VK_A`..=`VK_Z` when the active layout types no Latin letters.
fn virtual_key(letter: char) -> u32 {
    let layout = unsafe { GetKeyboardLayout(0) };
    let scan = unsafe { VkKeyScanExW(letter as u16, layout) };
    if scan != -1 && ((scan >> 8) & 0xff) == 0 {
        u32::from((scan & 0xff) as u16)
    } else {
        u32::from(letter.to_ascii_uppercase() as u8)
    }
}

fn instance() -> HINSTANCE {
    unsafe { GetModuleHandleW(None) }.unwrap_or_default().into()
}

fn register_class() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(hotkey_procedure),
            hInstance: instance(),
            lpszClassName: CLASS_NAME,
            ..Default::default()
        };
        unsafe { RegisterClassExW(&class) };
    });
}

fn dispatcher_hwnd() -> Option<HWND> {
    DISPATCHER.with(|slot| {
        if let Some(dispatcher) = slot.borrow().as_ref() {
            return Some(dispatcher.hwnd);
        }
        register_class();
        let hwnd = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                CLASS_NAME,
                w!(""),
                WINDOW_STYLE::default(),
                0,
                0,
                0,
                0,
                Some(HWND_MESSAGE),
                None,
                Some(instance()),
                None,
            )
        }
        .ok()?;
        *slot.borrow_mut() = Some(Dispatcher {
            hwnd,
            callbacks: HashMap::new(),
        });
        Some(hwnd)
    })
}

unsafe extern "system" fn hotkey_procedure(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_HOTKEY {
        let id = wparam.0 as i32;
        let callback = DISPATCHER.with(|slot| {
            slot.borrow()
                .as_ref()
                .and_then(|dispatcher| dispatcher.callbacks.get(&id).cloned())
        });
        if let Some(callback) = callback {
            callback();
        }
        return LRESULT(0);
    }
    unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_modifiers() {
        assert_eq!(
            win32_modifiers(ShortcutModifiers::ALT | ShortcutModifiers::SHIFT),
            MOD_ALT | MOD_SHIFT | MOD_NOREPEAT
        );
        assert_eq!(
            win32_modifiers(ShortcutModifiers::PRIMARY | ShortcutModifiers::SHIFT),
            MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT
        );
        assert_eq!(
            win32_modifiers(ShortcutModifiers::CONTROL),
            MOD_CONTROL | MOD_NOREPEAT
        );
    }

    #[test]
    fn registers_rejects_duplicate_and_unregisters_on_drop() {
        let mods = ShortcutModifiers::CONTROL | ShortcutModifiers::ALT | ShortcutModifiers::SHIFT;
        let (letter, first) = ['q', 'j', 'z', 'x']
            .into_iter()
            .find_map(|letter| GlobalShortcut::new(letter, mods, || {}).map(|hk| (letter, hk)))
            .expect("at least one rare chord is unclaimed on this machine");
        assert!(GlobalShortcut::new(letter, mods, || {}).is_none());
        drop(first);
        let second = GlobalShortcut::new(letter, mods, || {})
            .expect("dropping the first shortcut gives the key back");
        drop(second);
    }
}
