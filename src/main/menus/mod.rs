// The native menus, one file for each: the main menu (main_menu.rs), whose
// keys are shortcuts/'s, the app icon's (icon.rs), Chromium's page context menu
// (page.rs), and the menus Wren's own pages ask for, an item's of the sidebar
// (item.rs), the page info popover's (site.rs) and a download's
// (download.rs). Each lists its menu. What is chosen is done by the part the
// menu is about, or by app/ for the main menu and a page's context menu.

mod app_menu;
pub mod download;
mod icon;
pub mod item;
mod main_menu;
pub mod page;
pub mod site;

use wren::{Error, MainThread, MenuItem, NativeView};

pub use app_menu::{app_menu, chromium_command};
pub use download::download_menu_items;
#[cfg(target_os = "macos")]
pub use download::show_download_menu;
pub use icon::set_icon_menu;
pub use item::item_menu;
pub use main_menu::*;
#[cfg(target_os = "macos")]
pub use page::show_page_menu;
pub use site::{permission_menu_items, site_menu_items};
#[cfg(target_os = "macos")]
pub use site::{show_permission_menu, show_site_menu};

/// Shows `items` as a context menu at `point` in `view`, and hands the ID
/// of the item chosen, if any, to `done`.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn show_context_menu(
    mt: MainThread,
    view: NativeView,
    point: (f64, f64),
    items: &[MenuItem],
    done: impl FnOnce(Option<String>) + 'static,
) -> Result<(), Error> {
    let menu = mt.create_context_menu(view, point)?;
    let shown = menu.show(items, move |choice| done(choice.app_item));
    if shown.is_err() {
        let _ = menu.close();
    }
    shown
}

// `item`, greyed out unless `on`.
fn enabled(mut item: MenuItem, on: bool) -> MenuItem {
    if let MenuItem::Item { enabled, .. } = &mut item {
        *enabled = on;
    }
    item
}
