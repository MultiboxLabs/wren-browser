// What the app asks of the platform itself, beyond Wren and the window: one
// file here for each thing it asks for, its interface, and the same file in
// each platform's folder, its implementation. The rest of the app calls only
// what this module exports.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "windows")]
use self::windows as current;
#[cfg(target_os = "macos")]
use macos as current;

mod apps;
mod context_menu;
mod files;
mod installed_apps;
mod keyboard;
mod paths;
mod property_list;
mod secrets;
mod shortcut;
mod system;
mod updater;
mod window;

pub use apps::{RunningApp, frontmost_other_app};
#[cfg_attr(not(target_os = "windows"), allow(unused_imports))]
pub use context_menu::{
    ContextMenuAnchor, ContextMenuEntry, ContextMenuHandle, windows_close_context_menu,
    windows_cursor_screen_pos, windows_show_context_menu, windows_update_context_menu,
};
pub use files::{file_kind, file_thumbnail, file_type_icon};
pub use installed_apps::{installed_app_icon, is_app_installed, macos_app_preferences};
pub use keyboard::{Key, KeyWatch};
pub use paths::{data_dir, resources_dir, roaming_data_dir};
// Currently read only by macOS's Safari importer; kept cross-platform in the
// platform interface so callers remain `#[cfg]`-free.
#[cfg_attr(not(target_os = "macos"), allow(unused_imports))]
pub use paths::home_dir;
#[cfg_attr(not(target_os = "macos"), allow(unused_imports))]
pub use property_list::macos_read_property_list;
pub use secrets::{BrowserKey, chromium_key, decrypt};
pub use shortcut::GlobalShortcut;
pub use system::{OS_NAME, accent_colour, macos_open_full_disk_access, os_version};
pub use updater::{Updater, UpdaterOptions, UpdaterState};
pub use window::{
    Backdrop, DevToolsWindow, PageWindow, PopupContent, SavedFrame, WindowKind, WindowSize,
    close_other_key_window,
};

/// Whether closing the last window quits the app, as the platform's apps
/// do; or it keeps running with none, until the user quits it.
pub const QUITS_WITH_LAST_WINDOW: bool = current::QUITS_WITH_LAST_WINDOW;

/// Whether the platform supports Wren Runtime's Warn Before Quitting prompt.
pub const HAS_QUIT_WARNING: bool = current::HAS_QUIT_WARNING;

/// Whether the platform shows an application menu bar.
pub const HAS_MAIN_MENU: bool = current::HAS_MAIN_MENU;

/// Whether the platform draws movable native window buttons inside the
/// content area that the page positions with `PageWindow::set_macos_buttons`.
pub const HAS_NATIVE_WINDOW_BUTTONS: bool = current::HAS_NATIVE_WINDOW_BUTTONS;
