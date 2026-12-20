// The context menus of Wren's own pages (the app menu, a sidebar item's, a
// download's, page info's) and Chromium's page, side panel and text field
// menus. macOS shows them as native `NSMenu`s (macos.rs); Windows draws its
// own WinUI 3 popup and keeps track of the one open (windows.rs). Each file
// has the same three functions:
//
// - `show_app_items` shows Wren's own items at a point in a window.
// - `show_chromium_menu` answers Chromium's `App::context_menu`.
// - `changed` follows `ChangeKind::ContextMenu` for the menu showing.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::{changed, show_app_items, show_chromium_menu};

#[cfg(not(target_os = "macos"))]
mod windows;
#[cfg(not(target_os = "macos"))]
pub use windows::{OpenContextMenu, changed, show_app_items, show_chromium_menu};
