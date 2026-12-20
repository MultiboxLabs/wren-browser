// macOS's side of platform/system.rs.

use objc2_app_kit::{NSColor, NSColorSpace, NSWorkspace};
use objc2_foundation::{NSProcessInfo, NSString, NSURL};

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

pub fn macos_open_full_disk_access() {
    const PANE: &str = "x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles";
    if let Some(url) = NSURL::URLWithString(&NSString::from_str(PANE)) {
        NSWorkspace::sharedWorkspace().openURL(&url);
    }
}

// Wren Runtime's Warn Before Quitting prompt is macOS-only.
pub const HAS_QUIT_WARNING: bool = true;

// macOS shows an application menu bar at the top of the screen.
pub const HAS_MAIN_MENU: bool = true;
