// Where the pointer is, as a window sees it, and its moves: a local monitor
// of the app's mouse events, which sees each one before any view does. AppKit
// gives the key window the moves beyond it too, as it accepts them. Only the
// window in use has a part in the pointer, so the monitor is there only
// while it is, and a window not in use costs nothing as the pointer moves.

use std::cell::RefCell;
use std::ptr::NonNull;
use std::rc::Rc;

use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{NSEvent, NSEventMask, NSWindow};
use objc2_foundation::NSPoint;
use wren::MainThread;

use super::{PageWindow, is_active};

#[derive(Default)]
pub(super) struct PointerWatch {
    monitor: Option<Retained<AnyObject>>,
    moved: Option<Rc<dyn Fn()>>,
}

impl PointerWatch {
    pub(super) fn take_monitor(&mut self) -> Option<Retained<AnyObject>> {
        self.monitor.take()
    }
}

fn sync(window: &Retained<NSWindow>, watch: &RefCell<PointerWatch>) {
    let active = is_active(window);
    let moved = {
        let mut current = watch.borrow_mut();
        let Some(moved) = current.moved.clone() else {
            return;
        };
        if active && current.monitor.is_none() {
            current.monitor = add_monitor(moved.clone());
        } else if !active && let Some(stopped) = current.monitor.take() {
            remove_monitor(&stopped);
        }
        moved
    };
    moved();
}

impl PageWindow {
    pub fn pointer_place(&self) -> Option<(f64, f64)> {
        let content = self.window.contentView()?;
        let at =
            content.convertPoint_fromView(self.window.mouseLocationOutsideOfEventStream(), None);
        let y = match content.isFlipped() {
            true => at.y,
            false => content.bounds().size.height - at.y,
        };
        Some((at.x, y))
    }

    pub fn pointer_pressed(&self) -> bool {
        NSEvent::pressedMouseButtons() != 0
    }

    pub fn owns_pointer(&self) -> bool {
        if !is_active(&self.window) {
            return false;
        }
        let at = NSEvent::mouseLocation();
        let mtm = MainThreadMarker::new().unwrap();
        !frame_contains(&self.window, at)
            || NSWindow::windowNumberAtPoint_belowWindowWithWindowNumber(at, 0, mtm)
                == self.window.windowNumber()
    }

    // The monitor comes and goes with the window's use, and `moved` runs
    // as it does: the pointer became the window's, or stopped being so,
    // without moving. Calling again replaces the callback without leaking
    // focus observers.
    pub fn watch_pointer(&self, mt: MainThread, moved: impl Fn() + 'static) {
        self.window.setAcceptsMouseMovedEvents(true);
        let first = {
            let mut current = self.pointer_watch.borrow_mut();
            if let Some(stopped) = current.monitor.take() {
                remove_monitor(&stopped);
            }
            let first = current.moved.is_none();
            current.moved = Some(Rc::new(moved));
            first
        };
        sync(&self.window, &self.pointer_watch);
        if first {
            let (window, watch) = (self.window.clone(), self.pointer_watch.clone());
            self.after_focus_moves(mt, move || sync(&window, &watch));
        }
    }
}

// Runs `moved` on each of the app's pointer moves and drags, and as a button
// comes up, which may end a hold on the sidebar (windows/window/hover.rs),
// until the monitor is removed.
fn add_monitor(moved: Rc<dyn Fn()>) -> Option<Retained<AnyObject>> {
    let block = RcBlock::new(move |event: NonNull<NSEvent>| -> *mut NSEvent {
        moved();
        event.as_ptr()
    });
    let mask = NSEventMask::MouseMoved
        | NSEventMask::LeftMouseDragged
        | NSEventMask::RightMouseDragged
        | NSEventMask::OtherMouseDragged
        | NSEventMask::LeftMouseUp
        | NSEventMask::RightMouseUp
        | NSEventMask::OtherMouseUp;
    unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(mask, &block) }
}

pub(super) fn remove_monitor(monitor: &AnyObject) {
    unsafe { NSEvent::removeMonitor(monitor) };
}

// Whether `at`, on the screen, is within the window's frame.
fn frame_contains(window: &NSWindow, at: NSPoint) -> bool {
    let frame = window.frame();
    (frame.origin.x..frame.origin.x + frame.size.width).contains(&at.x)
        && (frame.origin.y..frame.origin.y + frame.size.height).contains(&at.y)
}
