// The window of `WindowKind::Panel`: an NSPanel with the non-activating
// style, the one kind of window AppKit lets take the keyboard while its app
// stays in the background. Its other panel ways are undone, so in all else
// it is a window like any other: it can be the main window, it stays on
// screen while the app is in the background, it is in the Window menu and
// the Dock's list of windows (`list`), it can go full screen, and Escape is
// its page's alone.

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObject};
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSApplication, NSBackingStoreType, NSPanel, NSResponder, NSWindow, NSWindowStyleMask,
};
use objc2_foundation::NSRect;

define_class!(
    #[unsafe(super(NSPanel, NSWindow, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "WrenPanel"]
    struct Panel;

    impl Panel {
        // A panel is never the main window; this one can be, as a window
        // can.
        #[unsafe(method(canBecomeMainWindow))]
        fn can_become_main_window(&self) -> bool {
            true
        }

        // A panel closes as Escape reaches it; a window does nothing.
        #[unsafe(method(cancelOperation:))]
        fn cancel_operation(&self, _sender: Option<&AnyObject>) {}
    }
);

/// A panel with `frame` as its content and `style`, which takes the
/// keyboard without bringing the app forward.
pub(super) fn open(
    mtm: MainThreadMarker,
    frame: NSRect,
    style: NSWindowStyleMask,
) -> Retained<NSWindow> {
    let style = style | NSWindowStyleMask::NonactivatingPanel;
    let panel: Retained<Panel> = unsafe {
        msg_send![
            Panel::alloc(mtm),
            initWithContentRect: frame,
            styleMask: style,
            backing: NSBackingStoreType::Buffered,
            defer: false,
        ]
    };
    let window = Retained::into_super(Retained::into_super(panel));
    window.setHidesOnDeactivate(false);
    window.setExcludedFromWindowsMenu(false);
    // AppKit lets a window go full screen unasked, but a panel only when
    // told to.
    super::full_screen::allow(&window, true);
    window
}

/// Lists `panel` in the Window menu, which the Dock's list of windows is
/// made from, by the title it has now. AppKit lists a window by itself but
/// never a panel, nor does it follow a panel's title, so this is called as
/// one is shown and as its title changes. AppKit takes it off the list as it
/// is hidden or closed.
pub(super) fn list(panel: &NSWindow) {
    let app = NSApplication::sharedApplication(MainThreadMarker::new().unwrap());
    // Adds the item if there is none.
    app.changeWindowsItem_title_filename(panel, &panel.title(), false);
}
