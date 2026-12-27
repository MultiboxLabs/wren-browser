// Context menus on Windows, drawn in place of Wren Runtime's: a WinUI 3 Fluent
// popup, with live Acrylic blur and submenus that open beside it, which the mouse
// and the keyboard both work, at each monitor's own scale. One menu is open at a
// time, as a session, and showing another ends it with nothing chosen. A page
// menu's session keeps the request, to list again when Chromium changes it.
//
// What is shown:
// - entries.rs: what a menu lists, from Wren's items and Chromium's;
// - keys.rs: the keys beside items, as Windows writes them;
// - layout.rs: WinUI 3's metrics, and where everything in a panel goes;
// - placement.rs: where a panel goes on the screen;
// - theme.rs: WinUI 3's light and dark colours, and which of them;
// - draw.rs: what a panel looks like; render.rs: what it is drawn with.
//
// What is open:
// - session.rs: the menu open now, its submenus, and what was chosen;
// - panel.rs: one panel of it; selection.rs: which of its rows is active;
// - popup.rs: a panel's window; open_animation.rs: its opening.
//
// What the user does:
// - messages.rs: the panels' window procedure; pointer.rs: the mouse;
// - hooks.rs: the keys, and what closes the menu; keyboard.rs: what a key does.

mod draw;
mod entries;
mod hooks;
mod keyboard;
mod keys;
mod layout;
mod messages;
mod open_animation;
mod panel;
mod placement;
mod pointer;
mod popup;
mod render;
mod selection;
mod session;
mod theme;

use wren::{
    Browser, ContextMenu, ContextMenuRequest, MainThread, MenuItem, NativeView, PopoverAnswer,
    Shortcut,
};

use crate::platform::{MenuIcon, MenuLook, PageMenuList};
use entries::{Choice, Entry, entries, page_entries};
use session::Opening;

// What the engine draws beside a menu's items: its look, the keys of the
// shortcut list, and the icons of Wren's items.
#[derive(Clone)]
pub struct MenuStyle {
    look: MenuLook,
    keys: Vec<Shortcut>,
    icon: fn(&str) -> Option<MenuIcon>,
}

impl MenuStyle {
    pub fn new(
        look: MenuLook,
        keys: Vec<Shortcut>,
        icon: fn(&str) -> Option<MenuIcon>,
    ) -> MenuStyle {
        MenuStyle { look, keys, icon }
    }
}

// A page menu's request, and what lists it again when Chromium changes it.
struct PageMenu {
    menu: ContextMenu,
    style: MenuStyle,
    list: PageMenuList,
}

pub fn show_context_menu(
    mt: MainThread,
    owner: NativeView,
    point: (f64, f64),
    items: &[MenuItem],
    browser: Option<Browser>,
    style: MenuStyle,
    done: impl FnOnce(Option<String>) + 'static,
) -> Result<(), String> {
    session::open(Opening {
        mt,
        owner,
        point,
        look: style.look,
        entries: entries(items, &style, None),
        page: None,
        done: Box::new(move |choice| match choice {
            Some(Choice::App(id)) => done(Some(id)),
            Some(Choice::Chromium(command)) => {
                if let Some(browser) = browser {
                    let _ = browser.run_chromium_command(command);
                }
                done(None);
            }
            Some(Choice::Page(_)) | None => done(None),
        }),
    })
}

pub fn show_page_menu(
    mt: MainThread,
    request: &ContextMenuRequest,
    owner: Option<NativeView>,
    style: MenuStyle,
    list: PageMenuList,
    done: impl FnOnce(String) + 'static,
) -> PopoverAnswer {
    let Some(owner) = owner else {
        return PopoverAnswer::Chromium;
    };
    let menu = request.menu;
    mt.later(move |_| {
        let Ok(request) = menu.read() else {
            let _ = menu.close();
            return;
        };
        let opened = session::open(Opening {
            mt,
            owner,
            // From the top left of `owner`, the web view whose `<wren-view>`
            // shows the page. `request.point` is from the page's own.
            point: request.container_point,
            look: style.look,
            entries: list_page(&request, &style, list),
            page: Some(PageMenu { menu, style, list }),
            done: Box::new(move |choice| match choice {
                Some(Choice::Page(name)) => {
                    let _ = menu.run(&name);
                }
                Some(Choice::App(id)) => {
                    let _ = menu.close();
                    done(id);
                }
                Some(Choice::Chromium(_)) | None => {
                    let _ = menu.close();
                }
            }),
        });
        if let Err(error) = opened {
            eprintln!("Wren showed no page menu: {error}");
            let _ = menu.close();
        }
    });
    PopoverAnswer::App
}

pub fn page_menu_changed(menu: ContextMenu) {
    let Some((style, list)) = session::page_listing(menu) else {
        return;
    };
    match menu.read() {
        Ok(request) => session::update(list_page(&request, &style, list)),
        Err(_) => session::finish(None),
    }
}

// What a page menu draws: Wren's list for it, or Chromium's own.
fn list_page(request: &ContextMenuRequest, style: &MenuStyle, list: PageMenuList) -> Vec<Entry> {
    match list(request) {
        Some(items) => entries(&items, style, Some((request.menu, &request.items))),
        None => page_entries(request.menu, &request.items),
    }
}
