// Which windows are in front of the window, for how much of it they cover
// (platform/window.rs). macOS gives anyone the windows' bounds. Only their
// names and pictures take the user's leave to record the screen.

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::NSWindow;
use objc2_core_foundation::CFRetained;
use objc2_core_graphics::{CGWindowListCopyWindowInfo, CGWindowListOption};
use objc2_foundation::{NSArray, NSDictionary, NSNumber, NSString, ns_string};

use super::PageWindow;
use crate::platform::window::WindowBounds;

type Info = NSDictionary<NSString, AnyObject>;

/// Below this, a window shows what is behind it.
const OPAQUE: f64 = 0.9;

impl PageWindow {
    /// Where the window is, and each window in front of it. Its level sets
    /// apart those that float over every app, such as the Dock, the menu bar
    /// and Picture in Picture. Those attached to it are its own, as the clear
    /// one Chromium lays over all of it for its bubbles is.
    pub fn windows_in_front(&self) -> Option<(WindowBounds, Vec<WindowBounds>)> {
        let own = self.window.windowNumber();
        let attached = attached(&self.window);
        let listed = CGWindowListCopyWindowInfo(
            CGWindowListOption::OptionOnScreenOnly | CGWindowListOption::ExcludeDesktopElements,
            0,
        )?;
        // SAFETY: CFArray and NSArray are one type to the system, and this one
        // holds dictionaries whose keys are strings.
        let listed: &NSArray<Info> = unsafe { CFRetained::as_ptr(&listed).cast().as_ref() };
        // From the front to the back.
        let mut in_front = Vec::new();
        for info in listed {
            let window = number(&info, ns_string!("kCGWindowNumber"))? as isize;
            if window == own {
                return Some((bounds(&info)?, in_front));
            }
            if !attached.contains(&window)
                && number(&info, ns_string!("kCGWindowLayer")) == Some(0.0)
                && number(&info, ns_string!("kCGWindowAlpha")).is_some_and(|alpha| alpha > OPAQUE)
            {
                in_front.extend(bounds(&info));
            }
        }
        None
    }
}

// The numbers of the windows attached to `window`, and to those.
fn attached(window: &NSWindow) -> Vec<isize> {
    window
        .childWindows()
        .iter()
        .flatten()
        .flat_map(|child| {
            let mut numbers = attached(&child);
            numbers.push(child.windowNumber());
            numbers
        })
        .collect()
}

fn number(info: &Info, key: &NSString) -> Option<f64> {
    let value = info.objectForKey(key)?;
    Some(value.downcast_ref::<NSNumber>()?.as_f64())
}

fn bounds(info: &Info) -> Option<WindowBounds> {
    let bounds = info.objectForKey(ns_string!("kCGWindowBounds"))?;
    // SAFETY: the system makes it, with strings for keys.
    let bounds: Retained<Info> = unsafe { Retained::cast_unchecked(bounds) };
    let (left, top) = (
        number(&bounds, ns_string!("X"))?,
        number(&bounds, ns_string!("Y"))?,
    );
    Some(WindowBounds {
        left,
        top,
        right: left + number(&bounds, ns_string!("Width"))?,
        bottom: top + number(&bounds, ns_string!("Height"))?,
    })
}
