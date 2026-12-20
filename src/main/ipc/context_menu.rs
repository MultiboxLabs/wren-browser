// Unified native context menu router: Wren Runtime's native `NSMenu` on macOS,
// and our native Win32 WinUI 3 Fluent popup (`platform::windows_show_context_menu`)
// on Windows across Wren's own menus (app menu, sidebar item, download, site /
// permission) and Chromium's page / side-panel / text-field context menus.

#[cfg(not(target_os = "macos"))]
use std::cell::RefCell;
use std::rc::Rc;

#[cfg(not(target_os = "macos"))]
use wren::{
    Browser, ContextMenuHost, ContextMenuItem, ContextMenuItemType, ContextMenuTrigger, NativeView,
    ShortcutAction, WebViewId, context_menu_item,
};
use wren::{ContextMenu, ContextMenuRequest, MainThread, MenuItem, PopoverAnswer};

use crate::app::State;
#[cfg(not(target_os = "macos"))]
use crate::app::strings;
use crate::menus;
#[cfg(not(target_os = "macos"))]
use crate::platform::{
    ContextMenuAnchor, ContextMenuEntry, ContextMenuHandle, windows_close_context_menu,
    windows_cursor_screen_pos, windows_show_context_menu, windows_update_context_menu,
};
#[cfg(not(target_os = "macos"))]
use crate::windows::Place;
use crate::windows::{self, BrowserWindow};
#[cfg(not(target_os = "macos"))]
use crate::{onboarding, settings, shortcuts};

/// The context menu open on Windows, which Wren draws itself.
#[cfg(not(target_os = "macos"))]
#[derive(Default)]
pub struct OpenContextMenu {
    open: RefCell<Option<OpenMenu>>,
}

#[cfg(not(target_os = "macos"))]
enum OpenMenu {
    App {
        handle: ContextMenuHandle,
    },
    Chromium {
        handle: ContextMenuHandle,
        menu: ContextMenu,
    },
}

#[cfg(not(target_os = "macos"))]
const LINK_OPEN_ITEMS: &[&str] = &[
    context_menu_item::OPEN_LINK_NEW_TAB,
    context_menu_item::OPEN_LINK_SPLIT_VIEW,
    context_menu_item::OPEN_LINK_NEW_WINDOW,
    context_menu_item::OPEN_LINK_INCOGNITO,
    context_menu_item::OPEN_LINK_ISOLATED,
];

/// Shows Wren's own context menu items: native `NSMenu` on macOS, or our native
/// Win32 WinUI 3 Fluent menu on Windows.
pub fn show_app_items(
    state: &Rc<State>,
    mt: MainThread,
    window: &BrowserWindow,
    point: (f64, f64),
    items: &[MenuItem],
    done: impl FnOnce(Option<String>) + 'static,
) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        let _ = state;
        menus::show_context_menu(mt, window.page.web_view.view(), point, items, done)
            .map_err(super::failed)
    }
    #[cfg(not(target_os = "macos"))]
    {
        dismiss_open(state);
        let entries = clean_separators(app_entries(state, items));
        let force_dark = is_incognito(window);
        let state_done = state.clone();
        let handle = windows_show_context_menu(
            mt,
            window.page.web_view.view(),
            ContextMenuAnchor::Client(point.0, point.1),
            force_dark,
            entries,
            move |chosen| {
                clear_if_app(&state_done);
                done(chosen);
            },
        )?;
        *state.context_menu.open.borrow_mut() = Some(OpenMenu::App { handle });
        Ok(())
    }
}

/// Answers Chromium's `App::context_menu`: native `NSMenu` on macOS, or our
/// native Win32 WinUI 3 Fluent menu on Windows for tabs, side panels, and
/// web-view text fields.
pub fn show_chromium_menu(
    state: &Rc<State>,
    mt: MainThread,
    request: &ContextMenuRequest,
) -> PopoverAnswer {
    #[cfg(target_os = "macos")]
    {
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
    #[cfg(not(target_os = "macos"))]
    {
        let Some((owner_view, force_dark)) = owner_for(state, request) else {
            return PopoverAnswer::Chromium;
        };
        // Capture the exact screen cursor pixel synchronously for mouse/touch
        // triggers: `<wren-view>` embeds tabs and side panels via DirectComposition
        // rather than positioned Win32 child HWNDs, so `tab.view()` does not
        // reflect the element's screen offset inside the browser window.
        let cursor_anchor = match request.trigger {
            ContextMenuTrigger::Mouse | ContextMenuTrigger::Touch => {
                windows_cursor_screen_pos().map(|(x, y)| ContextMenuAnchor::Screen(x, y))
            }
            _ => None,
        };
        let state = state.clone();
        let menu = request.menu;
        let link_url = request.link_url.clone();
        let browser = request.browser.clone();
        mt.later(move |_| {
            dismiss_open(&state);
            let Ok(snapshot) = menu.read() else {
                let _ = menu.close();
                return;
            };
            let anchor = cursor_anchor.unwrap_or(ContextMenuAnchor::Client(
                snapshot.point.0,
                snapshot.point.1,
            ));
            let entries = clean_separators(chromium_entries(menu, &snapshot));
            let state_done = state.clone();
            let shown = windows_show_context_menu(
                mt,
                owner_view,
                anchor,
                force_dark,
                entries,
                move |chosen| {
                    clear_if_chromium(&state_done, menu);
                    finish_chromium_choice(&state_done, mt, menu, link_url, browser, chosen);
                },
            );
            match shown {
                Ok(handle) => {
                    *state.context_menu.open.borrow_mut() =
                        Some(OpenMenu::Chromium { handle, menu });
                }
                Err(_) => {
                    let _ = menu.close();
                }
            }
        });
        PopoverAnswer::App
    }
}

/// Updates or closes the active Chromium context menu on `ChangeKind::ContextMenu`.
pub fn changed(state: &State, menu: ContextMenu) {
    #[cfg(target_os = "macos")]
    {
        let _ = (state, menu);
    }
    #[cfg(not(target_os = "macos"))]
    {
        let handle = match state.context_menu.open.borrow().as_ref() {
            Some(OpenMenu::Chromium { handle, menu: open }) if *open == menu => Some(*handle),
            _ => None,
        };
        let Some(handle) = handle else {
            return;
        };
        match menu.read() {
            Ok(snapshot) => {
                let entries = clean_separators(chromium_entries(menu, &snapshot));
                windows_update_context_menu(handle, entries);
            }
            Err(_) => {
                let _ = state.context_menu.open.take();
                windows_close_context_menu(handle);
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn clear_if_app(state: &State) {
    let is_app = matches!(
        state.context_menu.open.borrow().as_ref(),
        Some(OpenMenu::App { .. })
    );
    if is_app {
        let _ = state.context_menu.open.take();
    }
}

#[cfg(not(target_os = "macos"))]
fn clear_if_chromium(state: &State, menu: ContextMenu) {
    let matches = matches!(
        state.context_menu.open.borrow().as_ref(),
        Some(OpenMenu::Chromium { menu: open, .. }) if *open == menu
    );
    if matches {
        let _ = state.context_menu.open.take();
    }
}

#[cfg(not(target_os = "macos"))]
fn dismiss_open(state: &State) {
    let Some(open) = state.context_menu.open.take() else {
        return;
    };
    match open {
        OpenMenu::App { handle } => {
            windows_close_context_menu(handle);
        }
        OpenMenu::Chromium { handle, menu } => {
            windows_close_context_menu(handle);
            let _ = menu.close();
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn finish_chromium_choice(
    state: &Rc<State>,
    mt: MainThread,
    menu: ContextMenu,
    link_url: Option<String>,
    browser: Option<Browser>,
    chosen: Option<String>,
) {
    let Some(item) = chosen else {
        let _ = menu.close();
        return;
    };
    if item == menus::page::OPEN_LINK_IN_MINI_WREN {
        let _ = menu.close();
        if let Some(link) = link_url {
            windows::mini_wren::open_link(state, mt, link, browser);
        }
    } else {
        let _ = menu.run(&item);
    }
}

#[cfg(not(target_os = "macos"))]
fn is_incognito(window: &BrowserWindow) -> bool {
    matches!(
        window.place(),
        Some(Place::Profile {
            off_the_record: true,
            ..
        })
    )
}

#[cfg(not(target_os = "macos"))]
fn owner_for(state: &State, request: &ContextMenuRequest) -> Option<(NativeView, bool)> {
    match request.host {
        ContextMenuHost::Tab | ContextMenuHost::SidePanel => {
            let browser = request.browser.as_ref()?;
            let window = state.windows.of(browser)?;
            Some((window.page.web_view.view(), is_incognito(&window)))
        }
        ContextMenuHost::WebView => find_web_view(state, request.web_view?),
        _ => None,
    }
}

#[cfg(not(target_os = "macos"))]
fn find_web_view(state: &State, id: WebViewId) -> Option<(NativeView, bool)> {
    for window in state.windows.all() {
        if window.page.web_view.id() == id {
            return Some((window.page.web_view.view(), is_incognito(&window)));
        }
    }
    if let Some(page) = settings::window::current(state)
        && page.web_view.id() == id
    {
        return Some((page.web_view.view(), false));
    }
    if let Some(page) = onboarding::window(state)
        && page.web_view.id() == id
    {
        return Some((page.web_view.view(), false));
    }
    None
}

#[cfg(not(target_os = "macos"))]
fn app_entries(state: &State, items: &[MenuItem]) -> Vec<ContextMenuEntry> {
    items
        .iter()
        .filter_map(|item| match item {
            MenuItem::Separator => Some(ContextMenuEntry::Separator),
            MenuItem::Item {
                id,
                label,
                enabled,
                checked,
            } => {
                let action = match menus::chromium_command(id) {
                    Some(cmd) => ShortcutAction::Chromium(cmd),
                    None => ShortcutAction::App(id.clone()),
                };
                Some(ContextMenuEntry::Item {
                    id: id.clone(),
                    label: label.clone(),
                    enabled: *enabled,
                    checked: *checked,
                    radio: false,
                    shortcut: shortcuts::label_for(state, &action),
                    icon_png: None,
                    glyph: app_glyph(id),
                })
            }
            MenuItem::Submenu { label, items, .. } => {
                let children = clean_separators(app_entries(state, items));
                let has_items = children
                    .iter()
                    .any(|entry| !matches!(entry, ContextMenuEntry::Separator));
                Some(ContextMenuEntry::Submenu {
                    label: label.clone().unwrap_or_default(),
                    enabled: has_items,
                    icon_png: None,
                    glyph: None,
                    items: children,
                })
            }
            _ => None,
        })
        .collect()
}

#[cfg(not(target_os = "macos"))]
fn chromium_entries(menu: ContextMenu, request: &ContextMenuRequest) -> Vec<ContextMenuEntry> {
    let has_link = request.host != ContextMenuHost::WebView
        && request
            .link_url
            .as_deref()
            .is_some_and(|url| !url.is_empty());
    let link_enabled = has_link
        && request.items.iter().any(|item| {
            item.enabled
                && !item.hidden
                && item.name.as_deref().is_some_and(|name| {
                    name == context_menu_item::OPEN_LINK_IN_PROFILE
                        || LINK_OPEN_ITEMS.contains(&name)
                })
        });
    let anchor_index = if has_link {
        request
            .items
            .iter()
            .position(|item| item.name.as_deref() == Some(context_menu_item::OPEN_LINK_IN_PROFILE))
            .or_else(|| {
                request.items.iter().rposition(|item| {
                    item.name
                        .as_deref()
                        .is_some_and(|name| LINK_OPEN_ITEMS.contains(&name))
                })
            })
    } else {
        None
    };

    let mut out = Vec::with_capacity(request.items.len() + 1);
    for (index, item) in request.items.iter().enumerate() {
        let is_open_in_profile =
            item.name.as_deref() == Some(context_menu_item::OPEN_LINK_IN_PROFILE);
        if !is_open_in_profile && let Some(entry) = chromium_entry(menu, item) {
            out.push(entry);
        }
        if anchor_index == Some(index) {
            out.push(ContextMenuEntry::Item {
                id: menus::page::OPEN_LINK_IN_MINI_WREN.into(),
                label: strings::menus::page::OPEN_LINK_IN_MINI_WREN.into(),
                enabled: link_enabled,
                checked: false,
                radio: false,
                shortcut: None,
                icon_png: None,
                glyph: Some('\u{E8A7}'),
            });
        }
    }
    out
}

#[cfg(not(target_os = "macos"))]
fn chromium_entry(menu: ContextMenu, item: &ContextMenuItem) -> Option<ContextMenuEntry> {
    if item.hidden {
        return None;
    }
    match item.item_type {
        ContextMenuItemType::Separator => Some(ContextMenuEntry::Separator),
        ContextMenuItemType::Submenu => {
            let children: Vec<ContextMenuEntry> = item
                .submenu
                .iter()
                .filter_map(|child| chromium_entry(menu, child))
                .collect();
            let children = clean_separators(children);
            if children.is_empty() {
                return None;
            }
            let icon_png = item
                .has_icon
                .then(|| {
                    item.name
                        .as_deref()
                        .and_then(|name| menu.icon_png(name))
                        .filter(|bytes| !bytes.is_empty())
                })
                .flatten();
            let glyph = if icon_png.is_none() {
                item.name.as_deref().and_then(chromium_glyph)
            } else {
                None
            };
            Some(ContextMenuEntry::Submenu {
                label: item.label.clone(),
                enabled: item.enabled,
                icon_png,
                glyph,
                items: children,
            })
        }
        ContextMenuItemType::Command | ContextMenuItemType::Check | ContextMenuItemType::Radio => {
            let name = item.name.clone()?;
            let shortcut = item
                .key
                .as_deref()
                .map(|key| shortcuts::format_windows_shortcut(key, item.modifiers));
            let icon_png = item
                .has_icon
                .then(|| menu.icon_png(&name).filter(|bytes| !bytes.is_empty()))
                .flatten();
            let glyph = if icon_png.is_none() {
                chromium_glyph(&name)
            } else {
                None
            };
            Some(ContextMenuEntry::Item {
                id: name,
                label: item.label.clone(),
                enabled: item.enabled,
                checked: item.checked,
                radio: item.item_type == ContextMenuItemType::Radio,
                shortcut,
                icon_png,
                glyph,
            })
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn clean_separators(items: Vec<ContextMenuEntry>) -> Vec<ContextMenuEntry> {
    let mut cleaned = Vec::with_capacity(items.len());
    for item in items {
        if matches!(item, ContextMenuEntry::Separator) {
            if !cleaned.is_empty() && !matches!(cleaned.last(), Some(ContextMenuEntry::Separator)) {
                cleaned.push(ContextMenuEntry::Separator);
            }
        } else {
            cleaned.push(item);
        }
    }
    while matches!(cleaned.last(), Some(ContextMenuEntry::Separator)) {
        cleaned.pop();
    }
    cleaned
}

// Segoe Fluent Icons / Segoe MDL2 Assets Private Use Area codepoints for
// recognisable standard actions (matching WinUI 3 MenuFlyout conventions).
#[cfg(not(target_os = "macos"))]
fn chromium_glyph(name: &str) -> Option<char> {
    Some(match name {
        context_menu_item::BACK => '\u{E72B}',
        context_menu_item::FORWARD => '\u{E72A}',
        context_menu_item::RELOAD | context_menu_item::RELOAD_FRAME => '\u{E72C}',
        context_menu_item::SAVE_PAGE
        | context_menu_item::SAVE_LINK
        | context_menu_item::SAVE_IMAGE
        | context_menu_item::SAVE_MEDIA
        | context_menu_item::SAVE_VIDEO_FRAME
        | context_menu_item::SAVE_PLUGIN => '\u{E74E}',
        context_menu_item::PRINT => '\u{E749}',
        context_menu_item::OPEN_LINK_NEW_TAB
        | context_menu_item::OPEN_LINK_NEW_WINDOW
        | context_menu_item::OPEN_IMAGE_NEW_TAB
        | context_menu_item::OPEN_ORIGINAL_IMAGE_NEW_TAB
        | context_menu_item::OPEN_MEDIA_NEW_TAB => '\u{E8A7}',
        context_menu_item::UNDO => '\u{E7A7}',
        context_menu_item::REDO => '\u{E7A6}',
        context_menu_item::CUT => '\u{E8C6}',
        context_menu_item::COPY
        | context_menu_item::COPY_LINK
        | context_menu_item::COPY_LINK_TEXT
        | context_menu_item::COPY_LINK_TO_HIGHLIGHT
        | context_menu_item::COPY_IMAGE
        | context_menu_item::COPY_IMAGE_ADDRESS
        | context_menu_item::COPY_MEDIA_ADDRESS
        | context_menu_item::COPY_VIDEO_FRAME => '\u{E8C8}',
        context_menu_item::PASTE | context_menu_item::PASTE_AND_MATCH_STYLE => '\u{E77F}',
        context_menu_item::DELETE => '\u{E74D}',
        context_menu_item::SEARCH_WEB
        | context_menu_item::SEARCH_WEB_NEW_TAB
        | context_menu_item::SEARCH_IMAGE
        | context_menu_item::SEARCH_IMAGE_WITH_LENS
        | context_menu_item::SEARCH_VIDEO_FRAME
        | context_menu_item::SEARCH_VIDEO_FRAME_WITH_LENS => '\u{E721}',
        context_menu_item::INSPECT => '\u{EC7A}',
        context_menu_item::VIEW_SOURCE | context_menu_item::VIEW_FRAME_SOURCE => '\u{E943}',
        context_menu_item::TRANSLATE => '\u{E774}',
        context_menu_item::EMOJI => '\u{E76E}',
        context_menu_item::EXIT_FULLSCREEN => '\u{E73F}',
        context_menu_item::PICTURE_IN_PICTURE => '\u{E8A7}',
        _ => return None,
    })
}

#[cfg(not(target_os = "macos"))]
fn app_glyph(id: &str) -> Option<char> {
    Some(match id {
        menus::NEW_TAB | menus::item::NEW_TAB_IN_GROUP => '\u{E710}',
        menus::NEW_WINDOW | menus::NEW_INCOGNITO_WINDOW | menus::NEW_MINI_WREN => '\u{E8A7}',
        menus::OPEN_COMMAND_BAR | "chromium:find" => '\u{E721}',
        menus::COPY_URL | menus::item::COPY_LINK => '\u{E8C8}',
        menus::SHOW_DOWNLOADS => '\u{E896}',
        menus::SHOW_SETTINGS | "settings" => '\u{E713}',
        menus::TOGGLE_FULL_SCREEN => '\u{E740}',
        menus::BACK | menus::item::GO_BACK => '\u{E72B}',
        "chromium:forward" => '\u{E72A}',
        "chromium:reload" | "chromium:force-reload" | menus::item::RELOAD => '\u{E72C}',
        "chromium:reopen-closed-tab" => '\u{E7A7}',
        "chromium:save-page" => '\u{E74E}',
        "chromium:print" | "chromium:print-system" => '\u{E749}',
        "chromium:history" => '\u{E81C}',
        "chromium:extensions" => '\u{EA86}',
        "chromium:zoom-in" => '\u{E8A3}',
        "chromium:zoom-out" => '\u{E71F}',
        "chromium:developer-tools"
        | "chromium:inspect-elements"
        | "chromium:javascript-console"
        | "chromium:view-source" => '\u{E943}',
        "chromium:mute-site" | menus::item::MUTE => '\u{E74F}',
        menus::item::PIN_TAB => '\u{E718}',
        menus::item::ADD_FAVORITE | menus::item::TO_FAVORITES => '\u{E734}',
        menus::item::RENAME => '\u{E70F}',
        menus::item::NEW_FOLDER => '\u{E8F4}',
        menus::item::DELETE_FOLDER | menus::download::REMOVE => '\u{E74D}',
        menus::item::CLOSE | menus::CLOSE_TAB => '\u{E8BB}',
        menus::download::SHOW => '\u{E838}',
        menus::download::OPEN => '\u{E8E5}',
        _ => return None,
    })
}
