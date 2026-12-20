// The context menus on macOS: Wren Runtime's native `NSMenu`, which closes
// and follows Chromium's changes by itself.

use std::rc::Rc;

use wren::{ContextMenu, ContextMenuRequest, MainThread, MenuItem, PopoverAnswer};

use crate::app::State;
use crate::menus;
use crate::windows::{self, BrowserWindow};

pub fn show_app_items(
    _state: &Rc<State>,
    mt: MainThread,
    window: &BrowserWindow,
    point: (f64, f64),
    items: &[MenuItem],
    done: impl FnOnce(Option<String>) + 'static,
) -> Result<(), String> {
    menus::show_context_menu(mt, window.page.web_view.view(), point, items, done)
        .map_err(crate::ipc::failed)
}

pub fn show_chromium_menu(
    state: &Rc<State>,
    mt: MainThread,
    request: &ContextMenuRequest,
) -> PopoverAnswer {
    let state = state.clone();
    let link = request.link_url.clone();
    let browser = request.browser.clone();
    menus::show_page_menu(mt, request, move |chosen| {
        if chosen == menus::page::OPEN_LINK_IN_MINI_WREN
            && let Some(link) = link
        {
            windows::mini_wren::open_link(&state, mt, link, browser);
        }
    })
}

pub fn changed(_state: &State, _menu: ContextMenu) {}
