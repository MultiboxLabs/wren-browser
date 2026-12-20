// Context menus on macOS: Wren Runtime's native menus, which draw their own
// keys and icons, close the last menu, and follow Chromium's changes by
// themselves.

use wren::{
    Browser, ContextMenu, ContextMenuRequest, Error, MainThread, MenuItem, NativeView,
    PopoverAnswer, Shortcut,
};

use crate::platform::{MenuIcon, MenuLook, PageMenuList};

// Wren Runtime draws the keys and icons, in the system's look.
#[derive(Clone)]
pub struct MenuStyle;

impl MenuStyle {
    pub fn new(
        _look: MenuLook,
        _keys: Vec<Shortcut>,
        _icon: fn(&str) -> Option<MenuIcon>,
    ) -> MenuStyle {
        MenuStyle
    }
}

pub fn show_context_menu(
    mt: MainThread,
    owner: NativeView,
    point: (f64, f64),
    items: &[MenuItem],
    _browser: Option<Browser>,
    _style: MenuStyle,
    done: impl FnOnce(Option<String>) + 'static,
) -> Result<(), String> {
    let menu = mt
        .create_context_menu(owner, point)
        .map_err(|error| format!("{error:?}"))?;
    let shown = menu.show(items, move |choice| done(choice.app_item));
    if shown.is_err() {
        let _ = menu.close();
    }
    shown.map_err(|error| format!("{error:?}"))
}

pub fn show_page_menu(
    mt: MainThread,
    request: &ContextMenuRequest,
    _owner: Option<NativeView>,
    _style: MenuStyle,
    list: PageMenuList,
    done: impl FnOnce(String) + 'static,
) -> PopoverAnswer {
    let Some(items) = list(request) else {
        return PopoverAnswer::Chromium;
    };
    let menu = request.menu;
    mt.later(move |_| {
        let shown = menu.show(&items, move |choice| {
            if let Some(item) = choice.app_item {
                done(item);
            }
        });
        if let Err(error) = shown {
            if error != Error::ContextMenuClosed {
                eprintln!("Wren showed no page menu: {error:?}");
            }
            let _ = menu.close();
        }
    });
    PopoverAnswer::App
}

pub fn page_menu_changed(_menu: ContextMenu) {}
