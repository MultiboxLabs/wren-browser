// macOS's side of each part of platform/, under the same names.

pub mod apps;
pub mod context_menu;
pub mod files;
pub mod installed_apps;
pub mod keyboard;
pub mod paths;
pub mod property_list;
pub mod secrets;
pub mod shortcut;
pub mod system;
pub mod updater;
pub mod window;

// A Mac app keeps running with no window, as Chrome does, until the user
// quits it.
pub const QUITS_WITH_LAST_WINDOW: bool = false;

// Wren Runtime's Warn Before Quitting prompt is macOS-only.
pub const HAS_QUIT_WARNING: bool = true;

pub const SHOW_IN_FILE_MANAGER: &str = crate::app::strings::menus::download::SHOW_IN_FINDER;

// macOS shows an application menu bar at the top of the screen.
pub const HAS_MAIN_MENU: bool = true;

// macOS draws movable native window buttons inside the content area.
pub const HAS_NATIVE_WINDOW_BUTTONS: bool = true;
