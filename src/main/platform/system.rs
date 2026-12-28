// What the app reports of the system it runs on.

use super::current;

/// The name of the platform, as analytics reports it.
pub const OS_NAME: &str = current::system::OS_NAME;

/// The version of the system, as `"26.1.0"`.
pub fn os_version() -> String {
    current::system::os_version()
}

/// The machine's architecture, named as `std::env::consts::ARCH` names a
/// build's. The two differ where the system translates the build, as Rosetta
/// does. None if the system does not say.
pub fn machine_arch() -> Option<&'static str> {
    current::system::machine_arch()
}

/// The colour the user chose for the system's controls, such as a switch
/// that is on or a selected row, as `#rrggbb` in sRGB.
pub fn accent_colour() -> String {
    current::system::accent_colour()
}

/// Opens System Settings to macOS's Full Disk Access pane, where the user
/// lets Wren read protected browser data (such as Safari's). A no-op on
/// other platforms.
pub fn macos_open_full_disk_access() {
    current::system::macos_open_full_disk_access();
}

/// Whether the platform supports Wren Runtime's Warn Before Quitting prompt.
pub const HAS_QUIT_WARNING: bool = current::system::HAS_QUIT_WARNING;

/// Whether the platform shows an application menu bar.
pub const HAS_MAIN_MENU: bool = current::system::HAS_MAIN_MENU;
