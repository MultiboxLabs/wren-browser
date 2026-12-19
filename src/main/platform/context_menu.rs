// Native WinUI 3 Fluent context menus on Windows (`WS_POPUP` with Windows 11
// Acrylic, OS rounded corners, Direct2D/DirectWrite text & icons, cascading
// submenus, keyboard navigation, and multi-monitor DPI clamping). macOS uses
// Wren Runtime's native `NSMenu` directly.

use wren::{MainThread, NativeView};

/// Where a native Windows context menu opens.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
#[derive(Clone, Copy, Debug)]
pub enum ContextMenuAnchor {
    /// Logical DIPs relative to the top-left of the owner view's client area.
    Client(f64, f64),
    /// Physical screen pixels (captured synchronously on mouse/touch triggers).
    Screen(i32, i32),
}

/// An item in a native Windows Fluent context menu.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
#[derive(Clone, Debug)]
pub enum ContextMenuEntry {
    Separator,
    Item {
        id: String,
        label: String,
        enabled: bool,
        checked: bool,
        radio: bool,
        shortcut: Option<String>,
        icon_png: Option<Vec<u8>>,
        /// Optional Segoe Fluent Icons / Segoe MDL2 Assets Private Use Area
        /// glyph codepoint (e.g. `'\u{E8C8}'` for Copy), drawn when `icon_png`
        /// is absent.
        glyph: Option<char>,
    },
    Submenu {
        label: String,
        enabled: bool,
        icon_png: Option<Vec<u8>>,
        glyph: Option<char>,
        items: Vec<ContextMenuEntry>,
    },
}

/// Opaque handle to an open native Windows context menu session.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContextMenuHandle(pub(crate) u64);

/// Current physical screen cursor position on Windows, for anchoring mouse /
/// touch Chromium context menus at the exact click pixel inside `<wren-view>`.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub fn windows_cursor_screen_pos() -> Option<(i32, i32)> {
    #[cfg(target_os = "windows")]
    {
        super::windows::context_menu::cursor_screen_pos()
    }
    #[cfg(not(target_os = "windows"))]
    {
        None
    }
}

/// Shows a native Windows Fluent context menu owned by `owner_view`'s top-level
/// window and anchored at `anchor`. When `force_dark` is true (e.g. Incognito),
/// renders in dark mode; otherwise follows the Windows system theme. `done`
/// runs once from the event loop after the menu closes.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub fn windows_show_context_menu(
    mt: MainThread,
    owner_view: NativeView,
    anchor: ContextMenuAnchor,
    force_dark: bool,
    entries: Vec<ContextMenuEntry>,
    done: impl FnOnce(Option<String>) + 'static,
) -> Result<ContextMenuHandle, String> {
    #[cfg(target_os = "windows")]
    {
        super::windows::context_menu::show(mt, owner_view, anchor, force_dark, entries, done)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (mt, owner_view, anchor, force_dark, entries, done);
        Err("Native Windows context menus are only available on Windows.".into())
    }
}

/// Replaces the items of an already-open native Windows context menu (used when
/// Chromium updates a page menu asynchronously via `ChangeKind::ContextMenu`).
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub fn windows_update_context_menu(handle: ContextMenuHandle, entries: Vec<ContextMenuEntry>) {
    #[cfg(target_os = "windows")]
    {
        super::windows::context_menu::update(handle, entries);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (handle, entries);
    }
}

/// Closes an open native Windows context menu without invoking its `done`
/// callback (used when the caller tears down the request itself).
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub fn windows_close_context_menu(handle: ContextMenuHandle) {
    #[cfg(target_os = "windows")]
    {
        super::windows::context_menu::close(handle);
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = handle;
    }
}
