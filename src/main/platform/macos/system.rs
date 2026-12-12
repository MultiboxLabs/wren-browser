// macOS's side of platform/system.rs.

use objc2_app_kit::{NSColor, NSColorSpace, NSWorkspace};
use objc2_foundation::{NSBundle, NSProcessInfo, NSString, NSURL, ns_string};

use crate::platform::Privacy;

pub const OS_NAME: &str = "macos";

// The system's blue, should the accent colour have no sRGB form.
const BLUE: &str = "#007aff";

pub fn os_version() -> String {
    let version = NSProcessInfo::processInfo().operatingSystemVersion();
    format!(
        "{}.{}.{}",
        version.majorVersion, version.minorVersion, version.patchVersion
    )
}

pub fn app_version() -> Option<String> {
    let version = NSBundle::mainBundle()
        .objectForInfoDictionaryKey(ns_string!("CFBundleShortVersionString"))?;
    Some(version.downcast::<NSString>().ok()?.to_string())
}

pub fn accent_colour() -> String {
    let Some(accent) =
        NSColor::controlAccentColor().colorUsingColorSpace(&NSColorSpace::sRGBColorSpace())
    else {
        return BLUE.into();
    };
    let byte = |channel: f64| (channel.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!(
        "#{:02x}{:02x}{:02x}",
        byte(accent.redComponent()),
        byte(accent.greenComponent()),
        byte(accent.blueComponent())
    )
}

pub fn open_privacy_settings(what: Privacy) {
    let pane = match what {
        Privacy::FullDiskAccess => {
            "x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles"
        }
    };
    if let Some(url) = NSURL::URLWithString(&NSString::from_str(pane)) {
        NSWorkspace::sharedWorkspace().openURL(&url);
    }
}
