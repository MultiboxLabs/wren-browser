// Context menus, as each platform shows them: Wren's own lists, and
// Chromium's page, side panel and text field menus. macOS shows Wren
// Runtime's native menus; Windows draws its own Fluent menus in place of
// Wren Runtime's. One is open at a time, so showing one closes the last,
// whose `done` runs with nothing chosen. What a menu lists, the view that
// owns it and what a choice does are the caller's.

use wren::{
    Browser, ContextMenu, ContextMenuRequest, MainThread, MenuItem, NativeView, PopoverAnswer,
    Shortcut,
};

use super::current;

/// How a menu looks: as the system does, or dark, as over a window off the
/// record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuLook {
    System,
    Dark,
}

/// What the icon beside one of Wren's items shows, where the platform draws
/// icons in menus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuIcon {
    Add,
    Back,
    Close,
    Copy,
    Delete,
    Downloads,
    Favourite,
    FullScreen,
    Mute,
    NewFolder,
    Open,
    OpenNew,
    Pin,
    Reload,
    Rename,
    Search,
    Settings,
    ShowInFolder,
}

/// How a menu shows its items, beside what they are, as the platform keeps
/// it. A platform that draws its own menus keeps all of it, and macOS none,
/// as Wren Runtime draws its menus there.
#[derive(Clone)]
pub struct MenuStyle(current::context_menu::MenuStyle);

impl MenuStyle {
    /// `look`; `keys`, the shortcut list, for the keys beside Wren's items
    /// and Chromium's commands; and `icon`, the icon of one of Wren's items,
    /// by its ID.
    pub fn new(
        look: MenuLook,
        keys: Vec<Shortcut>,
        icon: fn(&str) -> Option<MenuIcon>,
    ) -> MenuStyle {
        MenuStyle(current::context_menu::MenuStyle::new(look, keys, icon))
    }
}

/// What lists a page menu: Wren's items for it, with Chromium's among them
/// as `MenuItem::Page`, or None for Chromium's own. A page menu lists again
/// when Chromium changes it while it is open.
pub type PageMenuList = fn(&ContextMenuRequest) -> Option<Vec<MenuItem>>;

/// Shows `items` as a context menu at `point` in `owner`, and hands the ID
/// of the item of Wren's chosen, if any, to `done`, from the event loop. A
/// `MenuItem::Chromium` in `items` runs on `browser` before `done`.
pub fn show_context_menu(
    mt: MainThread,
    owner: NativeView,
    point: (f64, f64),
    items: &[MenuItem],
    browser: Option<Browser>,
    style: MenuStyle,
    done: impl FnOnce(Option<String>) + 'static,
) -> Result<(), String> {
    current::context_menu::show_context_menu(mt, owner, point, items, browser, style.0, done)
}

/// Answers Chromium's `App::context_menu` for a page: shows what `list`
/// lists, and hands the ID of the item of Wren's chosen to `done`. Chromium
/// runs its own items. `owner` is the view the page is in, if the caller
/// knows it. Answers at once, and shows the menu from the event loop.
pub fn show_page_menu(
    mt: MainThread,
    request: &ContextMenuRequest,
    owner: Option<NativeView>,
    style: MenuStyle,
    list: PageMenuList,
    done: impl FnOnce(String) + 'static,
) -> PopoverAnswer {
    current::context_menu::show_page_menu(mt, request, owner, style.0, list, done)
}

/// Follows Chromium's change to a page menu (`ChangeKind::ContextMenu`)
/// while it is open.
pub fn page_menu_changed(menu: ContextMenu) {
    current::context_menu::page_menu_changed(menu)
}
