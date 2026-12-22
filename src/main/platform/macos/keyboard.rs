// macOS's side of platform/keyboard.rs: a local monitor of AppKit's events,
// which sees them before any view does.

use std::ptr::NonNull;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{NSEvent, NSEventMask, NSEventModifierFlags, NSEventType};
use wren::ShortcutModifiers;

use crate::platform::Key;

// AppKit's key code, which names the key whatever the layout.
const ESCAPE: u16 = 53;

pub struct KeyWatch(Retained<AnyObject>);

impl KeyWatch {
    pub fn new(take: impl Fn(Key) -> bool + 'static) -> Option<KeyWatch> {
        let block = RcBlock::new(move |event: NonNull<NSEvent>| -> *mut NSEvent {
            match key(unsafe { event.as_ref() }) {
                Some(key) if take(key) && !matches!(key, Key::NotHeld(_)) => std::ptr::null_mut(),
                _ => event.as_ptr(),
            }
        });
        let mask = NSEventMask::KeyDown | NSEventMask::FlagsChanged;
        let monitor =
            unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(mask, &block) }?;
        Some(KeyWatch(monitor))
    }
}

impl Drop for KeyWatch {
    fn drop(&mut self) {
        unsafe { NSEvent::removeMonitor(&self.0) };
    }
}

fn key(event: &NSEvent) -> Option<Key> {
    match event.r#type() {
        NSEventType::FlagsChanged => Some(Key::NotHeld(not_held(event.modifierFlags()))),
        NSEventType::KeyDown => (event.keyCode() == ESCAPE).then_some(Key::Escape),
        _ => None,
    }
}

fn not_held(flags: NSEventModifierFlags) -> ShortcutModifiers {
    [
        (NSEventModifierFlags::Command, ShortcutModifiers::PRIMARY),
        (NSEventModifierFlags::Shift, ShortcutModifiers::SHIFT),
        (NSEventModifierFlags::Option, ShortcutModifiers::ALT),
        (NSEventModifierFlags::Control, ShortcutModifiers::CONTROL),
    ]
    .into_iter()
    .filter(|(flag, _)| !flags.contains(*flag))
    .fold(ShortcutModifiers::empty(), |all, (_, modifier)| {
        all | modifier
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_modifiers_not_held_are_those_without_a_flag() {
        let held = NSEventModifierFlags::Command | NSEventModifierFlags::Option;
        assert_eq!(
            not_held(held),
            ShortcutModifiers::SHIFT | ShortcutModifiers::CONTROL
        );
    }
}
