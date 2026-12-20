// What a menu draws, from what it lists: Wren's `MenuItem`s, and Chromium's
// items of a page menu, as Fluent entries with their keys, icons and
// Segoe Fluent Icons glyphs, and with no separator at an end or twice.

use wren::{
    ChromiumCommand, ContextMenu, ContextMenuItem, ContextMenuItemType, MenuItem, ShortcutAction,
    context_menu_item,
};

use super::{MenuStyle, keys};
use crate::platform::MenuIcon;

/// An entry of a menu, as the engine lays out and draws it.
#[derive(Clone, Debug)]
pub(super) enum ContextMenuEntry {
    Separator,
    Item {
        choice: Choice,
        label: String,
        enabled: bool,
        checked: bool,
        radio: bool,
        shortcut: Option<String>,
        icon_png: Option<Vec<u8>>,
        /// A Segoe Fluent Icons or Segoe MDL2 Assets Private Use Area
        /// glyph, such as `'\u{E8C8}'` for Copy, drawn when `icon_png` is
        /// absent.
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

/// What choosing an item does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Choice {
    /// One of Wren's items, by its ID, handed to the caller.
    App(String),
    /// One of Chromium's items in a page menu, by its name, which Chromium
    /// runs.
    Page(String),
    /// A Chromium command, run on the menu's Browser.
    Chromium(ChromiumCommand),
}

/// The entries for `items`. `page` is the page menu they are for and its
/// items as Chromium last listed them, to look up each `MenuItem::Page`.
pub(super) fn entries(
    items: &[MenuItem],
    style: &MenuStyle,
    page: Option<(ContextMenu, &[ContextMenuItem])>,
) -> Vec<ContextMenuEntry> {
    let entries = items
        .iter()
        .filter_map(|item| entry(item, style, page))
        .collect();
    clean_separators(entries)
}

/// The entries for a page menu's own items, as Chromium lists them.
pub(super) fn page_entries(menu: ContextMenu, items: &[ContextMenuItem]) -> Vec<ContextMenuEntry> {
    let entries = items
        .iter()
        .filter_map(|item| chromium_entry(menu, item))
        .collect();
    clean_separators(entries)
}

fn entry(
    item: &MenuItem,
    style: &MenuStyle,
    page: Option<(ContextMenu, &[ContextMenuItem])>,
) -> Option<ContextMenuEntry> {
    match item {
        MenuItem::Separator => Some(ContextMenuEntry::Separator),
        MenuItem::Item {
            id,
            label,
            enabled,
            checked,
        } => Some(ContextMenuEntry::Item {
            choice: Choice::App(id.clone()),
            label: label.clone(),
            enabled: *enabled,
            checked: *checked,
            radio: false,
            shortcut: keys::label(&style.keys, &ShortcutAction::App(id.clone())),
            icon_png: None,
            glyph: (style.icon)(id).map(icon_glyph),
        }),
        // Wren Runtime labels these only on macOS, so one with no label of
        // Wren's has nothing to show here.
        MenuItem::Chromium {
            command,
            label,
            enabled,
        } => Some(ContextMenuEntry::Item {
            choice: Choice::Chromium(*command),
            label: label.clone()?,
            enabled: *enabled,
            checked: false,
            radio: false,
            shortcut: keys::label(&style.keys, &ShortcutAction::Chromium(*command)),
            icon_png: None,
            glyph: command_glyph(*command),
        }),
        MenuItem::Submenu { label, items, .. } => {
            let items = entries(items, style, page);
            let enabled = items
                .iter()
                .any(|entry| !matches!(entry, ContextMenuEntry::Separator));
            Some(ContextMenuEntry::Submenu {
                label: label.clone().unwrap_or_default(),
                enabled,
                icon_png: None,
                glyph: None,
                items,
            })
        }
        MenuItem::Page {
            name,
            label,
            enabled,
        } => {
            let (menu, listed) = page?;
            let mut entry = chromium_entry(menu, find(listed, name)?)?;
            if let ContextMenuEntry::Item {
                label: shown,
                enabled: on,
                ..
            }
            | ContextMenuEntry::Submenu {
                label: shown,
                enabled: on,
                ..
            } = &mut entry
            {
                if let Some(label) = label {
                    shown.clone_from(label);
                }
                *on &= *enabled;
            }
            Some(entry)
        }
        // The main menu's system items, which a context menu never lists.
        MenuItem::Role { .. } => None,
    }
}

// Chromium's item `name`, in the menu or one of its submenus.
fn find<'a>(items: &'a [ContextMenuItem], name: &str) -> Option<&'a ContextMenuItem> {
    items.iter().find_map(|item| {
        if item.name.as_deref() == Some(name) {
            Some(item)
        } else {
            find(&item.submenu, name)
        }
    })
}

fn chromium_entry(menu: ContextMenu, item: &ContextMenuItem) -> Option<ContextMenuEntry> {
    if item.hidden {
        return None;
    }
    let icon_png = || {
        item.has_icon
            .then(|| item.name.as_deref().and_then(|name| menu.icon_png(name)))
            .flatten()
            .filter(|bytes| !bytes.is_empty())
    };
    let glyph = |icon_png: &Option<Vec<u8>>| {
        icon_png
            .is_none()
            .then(|| item.name.as_deref().and_then(chromium_glyph))
            .flatten()
    };
    match item.item_type {
        ContextMenuItemType::Separator => Some(ContextMenuEntry::Separator),
        ContextMenuItemType::Submenu => {
            let items = page_entries(menu, &item.submenu);
            if items.is_empty() {
                return None;
            }
            let icon_png = icon_png();
            Some(ContextMenuEntry::Submenu {
                label: item.label.clone(),
                enabled: item.enabled,
                glyph: glyph(&icon_png),
                icon_png,
                items,
            })
        }
        ContextMenuItemType::Command | ContextMenuItemType::Check | ContextMenuItemType::Radio => {
            let name = item.name.clone()?;
            let icon_png = icon_png();
            Some(ContextMenuEntry::Item {
                label: item.label.clone(),
                enabled: item.enabled,
                checked: item.checked,
                radio: item.item_type == ContextMenuItemType::Radio,
                shortcut: item
                    .key
                    .as_deref()
                    .map(|key| keys::format(key, item.modifiers)),
                glyph: glyph(&icon_png),
                icon_png,
                choice: Choice::Page(name),
            })
        }
    }
}

fn clean_separators(entries: Vec<ContextMenuEntry>) -> Vec<ContextMenuEntry> {
    let mut cleaned = Vec::with_capacity(entries.len());
    for entry in entries {
        let separator = matches!(entry, ContextMenuEntry::Separator);
        let after_item = cleaned
            .last()
            .is_some_and(|last| !matches!(last, ContextMenuEntry::Separator));
        if !separator || after_item {
            cleaned.push(entry);
        }
    }
    while matches!(cleaned.last(), Some(ContextMenuEntry::Separator)) {
        cleaned.pop();
    }
    cleaned
}

// Segoe Fluent Icons codepoints, as WinUI 3's MenuFlyout uses them.

fn icon_glyph(icon: MenuIcon) -> char {
    match icon {
        MenuIcon::Add => '\u{E710}',
        MenuIcon::Back => '\u{E72B}',
        MenuIcon::Close => '\u{E8BB}',
        MenuIcon::Copy => '\u{E8C8}',
        MenuIcon::Delete => '\u{E74D}',
        MenuIcon::Downloads => '\u{E896}',
        MenuIcon::Favourite => '\u{E734}',
        MenuIcon::FullScreen => '\u{E740}',
        MenuIcon::Mute => '\u{E74F}',
        MenuIcon::NewFolder => '\u{E8F4}',
        MenuIcon::Open => '\u{E8E5}',
        MenuIcon::OpenNew => '\u{E8A7}',
        MenuIcon::Pin => '\u{E718}',
        MenuIcon::Reload => '\u{E72C}',
        MenuIcon::Rename => '\u{E70F}',
        MenuIcon::Search => '\u{E721}',
        MenuIcon::Settings => '\u{E713}',
        MenuIcon::ShowInFolder => '\u{E838}',
    }
}

fn command_glyph(command: ChromiumCommand) -> Option<char> {
    Some(match command {
        ChromiumCommand::Find => '\u{E721}',
        ChromiumCommand::Forward => '\u{E72A}',
        ChromiumCommand::Reload | ChromiumCommand::ForceReload => '\u{E72C}',
        ChromiumCommand::ReopenClosedTab => '\u{E7A7}',
        ChromiumCommand::SavePage => '\u{E74E}',
        ChromiumCommand::Print | ChromiumCommand::PrintUsingSystemDialog => '\u{E749}',
        ChromiumCommand::History => '\u{E81C}',
        ChromiumCommand::Extensions => '\u{EA86}',
        ChromiumCommand::ZoomIn => '\u{E8A3}',
        ChromiumCommand::ZoomOut => '\u{E71F}',
        ChromiumCommand::DeveloperTools
        | ChromiumCommand::InspectElements
        | ChromiumCommand::JavascriptConsole
        | ChromiumCommand::ViewSource => '\u{E943}',
        ChromiumCommand::MuteSite => '\u{E74F}',
        _ => return None,
    })
}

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
