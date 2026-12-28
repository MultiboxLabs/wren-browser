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
mod dialog;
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
pub use context_menu::{
    MenuIcon, MenuLook, MenuStyle, PageMenuList, page_menu_changed, show_context_menu,
    show_page_menu,
};
pub use dialog::{QUIT_BUTTON, ask};
pub use files::{
    SHOW_IN_FILE_MANAGER, drag_file, file_kind, file_thumbnail, file_type_icon, is_file_in_use,
};
pub use installed_apps::{installed_app_icon, is_app_installed, macos_app_preferences};
pub use keyboard::{Key, KeyWatch};
pub use paths::{data_dir, home_dir, resources_dir, roaming_data_dir};
pub use property_list::macos_read_property_list;
pub use secrets::{BrowserKey, chromium_key, decrypt};
pub use shortcut::GlobalShortcut;
pub use system::{
    HAS_MAIN_MENU, HAS_QUIT_WARNING, OS_NAME, accent_colour, machine_arch,
    macos_open_full_disk_access, os_version,
};
pub use updater::{Updater, UpdaterOptions, UpdaterState, windows_installer_hooks};
pub use window::{
    Backdrop, DevToolsWindow, HAS_NATIVE_WINDOW_BUTTONS, PageWindow, PopupContent,
    QUITS_WITH_LAST_WINDOW, SETTINGS_WINDOW_SIZE, SavedFrame, WindowKind, WindowSize,
    close_other_key_window, stay_behind,
};
