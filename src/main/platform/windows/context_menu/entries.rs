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
pub(super) enum Entry {
    Separator,
    Row(Row),
}

/// A row that can be pointed at.
#[derive(Clone, Debug)]
pub(super) struct Row {
    pub label: String,
    pub enabled: bool,
    pub icon: Option<Icon>,
    pub kind: RowKind,
}

impl Entry {
    pub fn row(&self) -> Option<&Row> {
        match self {
            Entry::Row(row) => Some(row),
            Entry::Separator => None,
        }
    }
}

impl Row {
    pub fn is_marked(&self) -> bool {
        matches!(self.kind, RowKind::Command { mark: Some(_), .. })
    }
}

#[derive(Clone, Debug)]
pub(super) enum RowKind {
    Command {
        choice: Choice,
        mark: Option<Mark>,
        shortcut: Option<String>,
    },
    Submenu(Vec<Entry>),
}

/// What says that a command is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mark {
    Check,
    Radio,
}

#[derive(Clone, Debug)]
pub(super) enum Icon {
    /// A picture of Chromium's, as a PNG.
    Png(Vec<u8>),
    /// A Segoe Fluent Icons or Segoe MDL2 Assets Private Use Area glyph, such
    /// as `'\u{E8C8}'` for Copy.
    Glyph(char),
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
) -> Vec<Entry> {
    let entries = items
        .iter()
        .filter_map(|item| entry(item, style, page))
        .collect();
    clean_separators(entries)
}

/// The entries for a page menu's own items, as Chromium lists them.
pub(super) fn page_entries(menu: ContextMenu, items: &[ContextMenuItem]) -> Vec<Entry> {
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
) -> Option<Entry> {
    let command = |label: String, enabled, action, choice, on: bool, glyph: Option<char>| Row {
        label,
        enabled,
        icon: glyph.map(Icon::Glyph),
        kind: RowKind::Command {
            choice,
            mark: on.then_some(Mark::Check),
            shortcut: keys::label(&style.keys, &action),
        },
    };
    let row = match item {
        MenuItem::Separator => return Some(Entry::Separator),
        MenuItem::Item {
            id,
            label,
            enabled,
            checked,
        } => command(
            label.clone(),
            *enabled,
            ShortcutAction::App(id.clone()),
            Choice::App(id.clone()),
            *checked,
            (style.icon)(id).map(icon_glyph),
        ),
        // Wren Runtime labels these only on macOS, so one with no label of
        // Wren's has nothing to show here.
        MenuItem::Chromium {
            command: id,
            label,
            enabled,
        } => command(
            label.clone()?,
            *enabled,
            ShortcutAction::Chromium(*id),
            Choice::Chromium(*id),
            false,
            command_glyph(*id),
        ),
        MenuItem::Submenu { label, items, .. } => {
            let items = entries(items, style, page);
            Row {
                label: label.clone().unwrap_or_default(),
                enabled: !items.is_empty(),
                icon: None,
                kind: RowKind::Submenu(items),
            }
        }
        MenuItem::Page {
            name,
            label,
            enabled,
        } => {
            let (menu, listed) = page?;
            let Entry::Row(mut row) = chromium_entry(menu, find(listed, name)?)? else {
                return Some(Entry::Separator);
            };
            if let Some(label) = label {
                row.label.clone_from(label);
            }
            row.enabled &= *enabled;
            row
        }
        // The main menu's system items, which a context menu never lists.
        MenuItem::Role { .. } => return None,
    };
    Some(Entry::Row(row))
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

fn chromium_entry(menu: ContextMenu, item: &ContextMenuItem) -> Option<Entry> {
    if item.hidden {
        return None;
    }
    let kind = match item.item_type {
        ContextMenuItemType::Separator => return Some(Entry::Separator),
        ContextMenuItemType::Submenu => {
            let items = page_entries(menu, &item.submenu);
            if items.is_empty() {
                return None;
            }
            RowKind::Submenu(items)
        }
        ContextMenuItemType::Command | ContextMenuItemType::Check | ContextMenuItemType::Radio => {
            RowKind::Command {
                choice: Choice::Page(item.name.clone()?),
                mark: item.checked.then_some(match item.item_type {
                    ContextMenuItemType::Radio => Mark::Radio,
                    _ => Mark::Check,
                }),
                shortcut: item
                    .key
                    .as_deref()
                    .map(|key| keys::format(key, item.modifiers))
                    .filter(|shortcut| !shortcut.is_empty()),
            }
        }
    };
    Some(Entry::Row(Row {
        label: item.label.clone(),
        enabled: item.enabled,
        icon: chromium_icon(menu, item),
        kind,
    }))
}

// Chromium's own picture for `item`, or else a glyph for what it does.
fn chromium_icon(menu: ContextMenu, item: &ContextMenuItem) -> Option<Icon> {
    let name = item.name.as_deref()?;
    let png = item.has_icon.then(|| menu.icon_png(name)).flatten();
    png.filter(|bytes| !bytes.is_empty())
        .map(Icon::Png)
        .or_else(|| chromium_glyph(name).map(Icon::Glyph))
}

fn clean_separators(entries: Vec<Entry>) -> Vec<Entry> {
    let mut cleaned = Vec::with_capacity(entries.len());
    for entry in entries {
        let after_row = matches!(cleaned.last(), Some(Entry::Row(_)));
        if after_row || matches!(entry, Entry::Row(_)) {
            cleaned.push(entry);
        }
    }
    if matches!(cleaned.last(), Some(Entry::Separator)) {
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

#[cfg(test)]
mod tests {
    use wren::{Shortcut, ShortcutModifiers};

    use super::*;
    use crate::platform::MenuLook;

    fn style() -> MenuStyle {
        let key = Shortcut::new(
            "c",
            ShortcutModifiers::PRIMARY,
            ShortcutAction::App("copy".into()),
        );
        MenuStyle::new(MenuLook::System, vec![key], |id| {
            (id == "copy").then_some(MenuIcon::Copy)
        })
    }

    fn item(id: &str, checked: bool) -> MenuItem {
        MenuItem::Item {
            id: id.into(),
            label: id.into(),
            enabled: true,
            checked,
        }
    }

    #[test]
    fn a_command_has_its_key_icon_and_mark() {
        let entries = entries(&[item("copy", false), item("pin", true)], &style(), None);
        let [Entry::Row(copy), Entry::Row(pin)] = &entries[..] else {
            panic!("two rows");
        };
        assert!(matches!(copy.icon, Some(Icon::Glyph('\u{E8C8}'))));
        assert!(matches!(
            &copy.kind,
            RowKind::Command { mark: None, shortcut: Some(key), .. } if key == "Ctrl+C"
        ));
        assert!(pin.icon.is_none());
        assert!(matches!(
            pin.kind,
            RowKind::Command {
                mark: Some(Mark::Check),
                shortcut: None,
                ..
            }
        ));
    }

    #[test]
    fn separators_only_stand_between_rows() {
        let separator = || MenuItem::Separator;
        let items = [
            separator(),
            item("a", false),
            separator(),
            separator(),
            item("b", false),
            separator(),
        ];
        let shown: Vec<bool> = entries(&items, &style(), None)
            .iter()
            .map(|entry| matches!(entry, Entry::Row(_)))
            .collect();
        assert_eq!(shown, [true, false, true]);
        assert!(entries(&[separator(), separator()], &style(), None).is_empty());
    }
}
