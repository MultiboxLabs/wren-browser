// macOS's side of platform/dialog.rs.

use objc2::MainThreadMarker;
use objc2_app_kit::{NSAlert, NSAlertFirstButtonReturn, NSAlertStyle};
use objc2_foundation::{NSString, ns_string};

pub const QUIT_BUTTON: &str = crate::app::strings::recovery::buttons::QUIT;

pub fn ask(title: &str, body: &str, buttons: &[&str]) -> Option<usize> {
    let alert = NSAlert::new(MainThreadMarker::new()?);
    alert.setAlertStyle(NSAlertStyle::Warning);
    alert.setMessageText(&NSString::from_str(title));
    alert.setInformativeText(&NSString::from_str(body));
    for (index, label) in buttons.iter().enumerate() {
        let button = alert.addButtonWithTitle(&NSString::from_str(label));
        // AppKit gives the first Return, and only one named Cancel Escape.
        if index > 0 && index + 1 == buttons.len() {
            button.setKeyEquivalent(ns_string!("\u{1b}"));
        }
    }
    usize::try_from(alert.runModal() - NSAlertFirstButtonReturn)
        .ok()
        .filter(|index| *index < buttons.len())
}
