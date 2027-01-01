// The native menus, a file or folder for each: the main menu (main_menu/), whose
// keys are shortcuts/'s, the app icon's (icon.rs), Chromium's page context menu
// (page.rs), and the menus Wren's own pages ask for, an item's of the sidebar
// (item.rs), a space's in the space switcher (space.rs), the page info
// popover's (site.rs) and a download's (download.rs). Each lists its menu,
// which `platform::show_context_menu` shows, with the style and icons below.
// What is chosen is done by the part the menu is about, by the page that asked
// where it has the UI for it, or by features/commands/ for the main menu.

pub mod download;
mod icon;
pub mod item;
pub mod main_menu;
pub mod page;
pub mod site;
pub mod space;

use wren::MenuItem;

use crate::app::State;
use crate::features::commands::FixedCommand;
use crate::features::shortcuts;
use crate::platform::{MenuIcon, MenuLook, MenuStyle};

pub use download::download_menu_items;
pub use icon::set_icon_menu;
pub use item::item_menu;
pub use main_menu::set_default_browser_item;
pub use site::{permission_menu_items, site_menu_items};
pub use space::{SpaceMenuChoice, space_menu_choice, space_menu_items};

/// How a context menu shows its items: `look`, the keys of the shortcut
/// list, and the icons below.
pub fn style(state: &State, look: MenuLook) -> MenuStyle {
    MenuStyle::new(look, shortcuts::active(state), icon)
}

// The icon beside an item of Wren's, where the platform draws one.
fn icon(id: &str) -> Option<MenuIcon> {
    if let Some(command) = FixedCommand::from_id(id) {
        return Some(match command {
            FixedCommand::NewTab => MenuIcon::Add,
            FixedCommand::NewWindow
            | FixedCommand::NewIncognitoWindow
            | FixedCommand::NewMiniWren => MenuIcon::OpenNew,
            FixedCommand::OpenCommandBar => MenuIcon::Search,
            FixedCommand::CopyUrl => MenuIcon::Copy,
            FixedCommand::ShowDownloads => MenuIcon::Downloads,
            FixedCommand::ShowSettings => MenuIcon::Settings,
            FixedCommand::ToggleFullScreen => MenuIcon::FullScreen,
            FixedCommand::Back => MenuIcon::Back,
            FixedCommand::CloseTab => MenuIcon::Close,
            _ => return None,
        });
    }
    Some(match id {
        item::NEW_TAB_IN_GROUP => MenuIcon::Add,
        page::OPEN_LINK_IN_MINI_WREN => MenuIcon::OpenNew,
        item::COPY_LINK => MenuIcon::Copy,
        site::SETTINGS => MenuIcon::Settings,
        item::GO_BACK => MenuIcon::Back,
        item::RELOAD => MenuIcon::Reload,
        item::MUTE => MenuIcon::Mute,
        item::PIN_TAB => MenuIcon::Pin,
        item::ADD_FAVORITE | item::TO_FAVORITES => MenuIcon::Favourite,
        item::RENAME | space::RENAME => MenuIcon::Rename,
        item::NEW_FOLDER => MenuIcon::NewFolder,
        item::DELETE_FOLDER | space::DELETE | download::REMOVE => MenuIcon::Delete,
        item::CLOSE => MenuIcon::Close,
        download::SHOW => MenuIcon::ShowInFolder,
        download::OPEN => MenuIcon::Open,
        _ => return None,
    })
}

// `item`, greyed out unless `on`.
fn enabled(mut item: MenuItem, on: bool) -> MenuItem {
    if let MenuItem::Item { enabled, .. } = &mut item {
        *enabled = on;
    }
    item
}

// `item`, with a tick beside it if `on`.
fn checked(mut item: MenuItem, on: bool) -> MenuItem {
    if let MenuItem::Item { checked, .. } = &mut item {
        *checked = on;
    }
    item
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn download_remove_does_not_collide_with_sidebar_item_remove_icon() {
        assert_ne!(download::REMOVE, item::REMOVE);
        assert_eq!(icon(download::REMOVE), Some(MenuIcon::Delete));
        assert_eq!(icon(item::REMOVE), None);
    }
}
