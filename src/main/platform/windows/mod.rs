// Windows' side of each part of platform/, under the same names.

pub mod apps;
pub mod context_menu;
pub mod files;
pub mod installed_apps;
pub mod keyboard;
pub mod paths;
pub mod secrets;
pub mod shortcut;
pub mod system;
pub mod updater;
pub mod window;

// A Windows app quits when its last window closes.
pub const QUITS_WITH_LAST_WINDOW: bool = true;

// Wren Runtime's Warn Before Quitting prompt is macOS-only.
pub const HAS_QUIT_WARNING: bool = false;

pub const SHOW_IN_FILE_MANAGER: &str = crate::app::strings::menus::download::SHOW_IN_EXPLORER;

// Windows has no global application menu bar.
pub const HAS_MAIN_MENU: bool = false;

// Windows draws window controls in the page rather than movable native buttons.
pub const HAS_NATIVE_WINDOW_BUTTONS: bool = false;
