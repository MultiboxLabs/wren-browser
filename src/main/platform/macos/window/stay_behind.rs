// An app that stays behind the other apps' windows, for a run started behind
// the user's (testing/). Leaving out Wren's own calls that bring it forward is
// not enough: Wren Runtime activates the app itself when Chromium asks to
// activate a Browser, such as for a switch to one of its tabs
// (Wren_AttachBrowserToView in WrenBrowser.h), and has no setting against it.
// It runs in this process, so AppKit's methods are replaced for both.

use std::mem::transmute;
use std::sync::atomic::{AtomicBool, Ordering};

use objc2::ffi::NSUInteger;
use objc2::runtime::{AnyClass, AnyObject, Bool, Imp, Sel};
use objc2::{ClassType, sel};
use objc2_app_kit::{NSApplication, NSRunningApplication, NSWindow};

// Set once, as a run starts, before any window is shown.
static STAYS_BEHIND: AtomicBool = AtomicBool::new(false);

/// Whether the app stays behind the other apps' windows (`stay_behind`).
pub(super) fn stays_behind() -> bool {
    STAYS_BEHIND.load(Ordering::Relaxed)
}

/// Has nothing in this process bring an app forward from now on, for as long
/// as it runs. A window can still be ordered in: AppKit keeps a window of an
/// app that is not in front under the window that has the keyboard.
pub fn stay_behind() {
    if STAYS_BEHIND.swap(true, Ordering::Relaxed) {
        return;
    }
    // SAFETY: each function takes and answers what the method it replaces
    // does, after the receiver and the selector every method takes.
    unsafe {
        replace(
            NSApplication::class(),
            sel!(activate),
            transmute::<extern "C-unwind" fn(&AnyObject, Sel), Imp>(activate),
        );
        replace(
            NSApplication::class(),
            sel!(activateIgnoringOtherApps:),
            transmute::<extern "C-unwind" fn(&AnyObject, Sel, Bool), Imp>(
                activate_ignoring_other_apps,
            ),
        );
        replace(
            NSRunningApplication::class(),
            sel!(activateWithOptions:),
            transmute::<extern "C-unwind" fn(&AnyObject, Sel, NSUInteger) -> Bool, Imp>(
                activate_with_options,
            ),
        );
        replace(
            NSWindow::class(),
            sel!(orderFrontRegardless),
            transmute::<extern "C-unwind" fn(&NSWindow, Sel), Imp>(order_front_regardless),
        );
    }
}

// SAFETY: `with` must have the signature of `class`'s `method`.
unsafe fn replace(class: &AnyClass, method: Sel, with: Imp) {
    match class.instance_method(method) {
        Some(found) => {
            unsafe { found.set_implementation(with) };
        }
        None => eprintln!("Wren may come in front: AppKit has no {class} {method} to replace."),
    }
}

extern "C-unwind" fn activate(_: &AnyObject, _: Sel) {}

extern "C-unwind" fn activate_ignoring_other_apps(_: &AnyObject, _: Sel, _: Bool) {}

// Answers that the app was not activated.
extern "C-unwind" fn activate_with_options(_: &AnyObject, _: Sel, _: NSUInteger) -> Bool {
    Bool::NO
}

// Orders the window in front of the app's own alone.
extern "C-unwind" fn order_front_regardless(window: &NSWindow, _: Sel) {
    window.orderFront(None);
}
