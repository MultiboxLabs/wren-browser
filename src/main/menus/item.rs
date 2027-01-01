// The menu of an item of the sidebar: a tab of the list, a pinned tab, a
// favourite, a folder or a group. One menu for them all, built in sections,
// each there when it applies to the item: its page, its group and its
// split, its name, closing it, and last, where it is kept. So a pinned tab
// that is open has what a tab of the list has, where it applies. Several
// rows marked together, of the list or of the pins, have what acts on them
// all, and nothing that is about one page.
//
// What is chosen is done by sidebar/items/menu.rs, which also finds the item
// (`Subject`).

use wren::{MenuItem, SplitLayout, TabGroupColor};

use super::{checked, enabled};
use crate::app::strings;
use crate::db::PinId;
use crate::features::sidebar::items::menu::{Subject, What};
use crate::features::tabs::groups;
use crate::features::windows::Place;

pub const OPEN: &str = "open";
pub const RELOAD: &str = "reload";
pub const UNLOAD: &str = "unload";
pub const DUPLICATE: &str = "duplicate";
pub const COPY_LINK: &str = "copy-link";
pub const MUTE: &str = "mute";
pub const GO_BACK: &str = "go-back";
pub const UPDATE_URL: &str = "update-url";
pub const PIN_TAB: &str = "pin-tab";
pub const ADD_FAVORITE: &str = "add-favorite";
pub const TO_FAVORITES: &str = "to-favorites";
pub const TO_SPACE: &str = "to-space";
pub const NEW_GROUP: &str = "new-group";
/// Add Tab to Group's items are this and the group's ID.
pub const JOIN_GROUP: &str = "group:";
/// Add Tabs to Folder's items are this and the folder's ID.
pub const JOIN_FOLDER: &str = "folder:";
pub const LEAVE_GROUP: &str = "leave-group";
pub const SPLIT: &str = "split";
pub const SWAP: &str = "swap";
pub const LAYOUT: &str = "layout";
pub const UNSPLIT: &str = "unsplit";
/// The page's to do, as it has the field: for a pin, a folder and a group.
pub const RENAME: &str = "rename";
/// Keeps a favourite open in the background, or no longer.
pub const KEEP_WARM: &str = "keep-warm";
/// The page names the folder made, as it has the field.
pub const NEW_FOLDER: &str = "new-folder";
pub const CLOSE: &str = "close";
pub const CLOSE_OTHERS: &str = "close-others";
pub const CLOSE_BELOW: &str = "close-below";
/// Unpin, or Remove from Favourites.
pub const REMOVE: &str = "remove";
/// The page's to do, as it asks first.
pub const DELETE_FOLDER: &str = "delete-folder";
pub const NEW_TAB_IN_GROUP: &str = "new-tab-in-group";
/// Colour's items are this and the colour's name.
pub const COLOR: &str = "color:";
pub const UNGROUP: &str = "ungroup";
pub const CLOSE_GROUP: &str = "close-group";

/// The items of `subject`'s menu, built purely from the capabilities
/// precomputed on `subject`.
pub fn item_menu(subject: &Subject) -> Vec<MenuItem> {
    let sections = match &subject.what {
        What::Listed {
            muted,
            can_unload,
            in_group,
            other_groups,
            split_layout,
            can_split,
            can_close_others,
            can_close_below,
            ..
        } => {
            // What a tab is shown with, in one section: its group, then
            // its split.
            let mut with = joins(other_groups, false);
            if *in_group {
                with.push(MenuItem::item(
                    LEAVE_GROUP,
                    strings::menus::item::REMOVE_FROM_GROUP,
                ));
            }
            with.extend(split(*split_layout, *can_split, true));
            vec![
                page(Some(*muted), *can_unload, true),
                with,
                closes_tab(*can_close_others, *can_close_below),
                keeps_tab(&subject.place, false),
            ]
        }
        What::Marked {
            other_groups,
            can_unload,
            ..
        } => vec![
            joins(other_groups, true),
            unloads_or_closes(*can_unload),
            keeps_tab(&subject.place, true),
        ],
        What::MarkedPins {
            folders,
            has_open_pins,
            can_unload,
            ..
        } => vec![
            joins_folder(folders),
            if *has_open_pins {
                unloads_or_closes(*can_unload)
            } else {
                Vec::new()
            },
            keeps_pin(false, &subject.place),
        ],
        What::Kept {
            favorite,
            kept_warm,
            muted,
            can_unload,
            split_layout,
            ..
        } => {
            let is_open = muted.is_some();
            let away = !subject.away().is_empty();
            vec![
                opens(is_open),
                page(*muted, *can_unload, false),
                goes_back(away),
                if is_open {
                    split(*split_layout, false, false)
                } else {
                    Vec::new()
                },
                if *favorite {
                    names_favorite(*kept_warm)
                } else {
                    names()
                },
                closes_pin(is_open),
                keeps_pin(*favorite, &subject.place),
            ]
        }
        What::Folder(_) => vec![
            names(),
            vec![MenuItem::item(
                DELETE_FOLDER,
                strings::menus::item::DELETE_FOLDER,
            )],
        ],
        What::Group { current_color, .. } => vec![
            vec![
                MenuItem::item(NEW_TAB_IN_GROUP, strings::menus::item::NEW_TAB_IN_GROUP),
                MenuItem::item(RENAME, strings::menus::item::RENAME_GROUP),
                MenuItem::submenu(
                    strings::menus::item::COLOUR,
                    color_items(*current_color, COLOR),
                ),
            ],
            vec![
                MenuItem::item(UNGROUP, strings::menus::item::UNGROUP),
                MenuItem::item(CLOSE_GROUP, strings::menus::item::CLOSE_GROUP),
            ],
        ],
    };
    joined(sections)
}

// The sections that have items, with a line between each two.
fn joined(sections: Vec<Vec<MenuItem>>) -> Vec<MenuItem> {
    let mut items = Vec::new();
    for section in sections.into_iter().filter(|section| !section.is_empty()) {
        if !items.is_empty() {
            items.push(MenuItem::Separator);
        }
        items.extend(section);
    }
    items
}

// A kept tab that is not open, which the menu opens.
fn opens(is_open: bool) -> Vec<MenuItem> {
    if is_open {
        Vec::new()
    } else {
        vec![MenuItem::item(OPEN, strings::menus::item::OPEN)]
    }
}

// What acts on the item's page: on its Chromium tab if it has one (`muted` is
// `Some`), and its link, which a kept tab has open or not. `include_duplicate`
// places Duplicate after Reload for listed tabs, copying a split whole.
fn page(muted: Option<bool>, can_unload: bool, include_duplicate: bool) -> Vec<MenuItem> {
    let mut items = Vec::new();
    if muted.is_some() {
        items.push(MenuItem::item(RELOAD, strings::menus::item::RELOAD));
    }
    if include_duplicate {
        items.push(MenuItem::item(DUPLICATE, strings::menus::item::DUPLICATE));
    }
    items.push(MenuItem::item(COPY_LINK, strings::menus::item::COPY_LINK));
    if let Some(muted) = muted {
        items.push(MenuItem::item(
            MUTE,
            if muted {
                strings::menus::item::UNMUTE_TAB
            } else {
                strings::menus::item::MUTE_TAB
            },
        ));
        // Last, out of the way of what is chosen more often.
        items.push(enabled(
            MenuItem::item(UNLOAD, strings::menus::item::UNLOAD_TAB),
            can_unload,
        ));
    }
    items
}

// For a kept tab away from its page: back to it, or keep where it is now.
fn goes_back(away: bool) -> Vec<MenuItem> {
    if !away {
        return Vec::new();
    }
    vec![
        MenuItem::item(GO_BACK, strings::menus::item::GO_BACK_TO_PINNED_URL),
        MenuItem::item(UPDATE_URL, strings::menus::item::UPDATE_TO_CURRENT_URL),
    ]
}

// Where a tab of the list can be kept, or `several` marked together, as
// the window it is in allows: pins only in a window on a space, and
// favourites not in an off-the-record one.
fn keeps_tab(place: &Place, several: bool) -> Vec<MenuItem> {
    let pin = if several {
        strings::menus::item::PIN_TABS
    } else {
        strings::menus::item::PIN_TAB
    };
    vec![
        enabled(MenuItem::item(PIN_TAB, pin), place.space().is_some()),
        enabled(
            MenuItem::item(ADD_FAVORITE, strings::menus::item::ADD_TO_FAVOURITES),
            !place.is_off_the_record(),
        ),
    ]
}

// Where else a kept tab can be kept, a favourite among the space's pins, in
// a window on a space, and a pinned tab among the favourites; and keeping
// it no longer.
fn keeps_pin(favorite: bool, place: &Place) -> Vec<MenuItem> {
    if favorite {
        let in_space = place.space().is_some();
        vec![
            enabled(
                MenuItem::item(TO_SPACE, strings::menus::item::PIN_TO_SPACE),
                in_space,
            ),
            MenuItem::item(REMOVE, strings::menus::item::REMOVE_FROM_FAVOURITES),
        ]
    } else {
        vec![
            MenuItem::item(TO_FAVORITES, strings::menus::item::MOVE_TO_FAVOURITES),
            MenuItem::item(REMOVE, strings::menus::item::UNPIN),
        ]
    }
}

// The groups a tab of the list can join, or `several` tabs marked together.
fn joins(other_groups: &[(String, String)], several: bool) -> Vec<MenuItem> {
    let (new, join) = if several {
        (
            strings::menus::item::ADD_TABS_TO_NEW_GROUP,
            strings::menus::item::ADD_TABS_TO_GROUP,
        )
    } else {
        (
            strings::menus::item::ADD_TAB_TO_NEW_GROUP,
            strings::menus::item::ADD_TAB_TO_GROUP,
        )
    };
    let others: Vec<MenuItem> = other_groups
        .iter()
        .map(|(id, name)| MenuItem::item(format!("{JOIN_GROUP}{id}"), name.as_str()))
        .collect();
    let mut items = vec![MenuItem::item(NEW_GROUP, new)];
    if !others.is_empty() {
        items.push(MenuItem::submenu(join, others));
    }
    items
}

// A tab's split: its sides and its layout, and for a tab of the list
// (`leaves`), leaving it, or joining the active tab in one. A split pin
// stays a split until one side closes.
fn split(layout: Option<SplitLayout>, can_split: bool, leaves: bool) -> Vec<MenuItem> {
    let Some(layout) = layout else {
        if !leaves {
            return Vec::new();
        }
        return vec![enabled(
            MenuItem::item(SPLIT, strings::menus::item::OPEN_IN_SPLIT_VIEW),
            can_split,
        )];
    };
    let stacked = layout == SplitLayout::Stacked;
    let mut items = vec![
        MenuItem::item(SWAP, strings::menus::item::SWAP_SIDES),
        MenuItem::item(
            LAYOUT,
            if stacked {
                strings::menus::item::SHOW_SIDE_BY_SIDE
            } else {
                strings::menus::item::SHOW_STACKED
            },
        ),
    ];
    if leaves {
        items.push(MenuItem::item(
            UNSPLIT,
            strings::menus::item::EXIT_SPLIT_VIEW,
        ));
    }
    items
}

// The folder marked pinned tabs can go into: a new one, made where the
// first of them is, or one of the space's `folders`.
fn joins_folder(folders: &[(PinId, String)]) -> Vec<MenuItem> {
    let into: Vec<MenuItem> = folders
        .iter()
        .map(|(id, name)| MenuItem::item(format!("{JOIN_FOLDER}{id}"), name.as_str()))
        .collect();
    let mut items = vec![MenuItem::item(
        NEW_FOLDER,
        strings::menus::item::ADD_TABS_TO_NEW_FOLDER,
    )];
    if !into.is_empty() {
        items.push(MenuItem::submenu(
            strings::menus::item::ADD_TABS_TO_FOLDER,
            into,
        ));
    }
    items
}

// A pinned tab's name, or a folder's, and a folder made beside the one or in
// the other.
fn names() -> Vec<MenuItem> {
    vec![
        MenuItem::item(RENAME, strings::menus::item::RENAME),
        MenuItem::item(NEW_FOLDER, strings::menus::item::NEW_FOLDER),
    ]
}

// A favourite's name, and whether it is kept open in the background.
fn names_favorite(kept_warm: bool) -> Vec<MenuItem> {
    vec![
        MenuItem::item(RENAME, strings::menus::item::RENAME),
        checked(
            MenuItem::item(KEEP_WARM, strings::menus::item::KEEP_TAB_WARM),
            kept_warm,
        ),
    ]
}

// Closing a tab of the list, and the list's other tabs, or those below it:
// those of other rows, as a split's two are one row.
fn closes_tab(can_close_others: bool, can_close_below: bool) -> Vec<MenuItem> {
    vec![
        MenuItem::item(CLOSE, strings::menus::item::CLOSE_TAB),
        enabled(
            MenuItem::item(CLOSE_OTHERS, strings::menus::item::CLOSE_OTHER_TABS),
            can_close_others,
        ),
        enabled(
            MenuItem::item(CLOSE_BELOW, strings::menus::item::CLOSE_TABS_BELOW),
            can_close_below,
        ),
    ]
}

// Unloading or closing the tabs of rows marked together.
fn unloads_or_closes(can_unload: bool) -> Vec<MenuItem> {
    vec![
        enabled(
            MenuItem::item(UNLOAD, strings::menus::item::UNLOAD_TABS),
            can_unload,
        ),
        MenuItem::item(CLOSE, strings::menus::item::CLOSE_TABS),
    ]
}

// Closing an open kept tab's tabs, which leaves it unopened.
fn closes_pin(is_open: bool) -> Vec<MenuItem> {
    if is_open {
        vec![MenuItem::item(CLOSE, strings::menus::item::CLOSE_TAB)]
    } else {
        Vec::new()
    }
}

// The items of a group's Colour menu, its own checked: each one's ID is
// `prefix` and the colour's place in `COLORS` (`groups::set_color`).
fn color_items(current: TabGroupColor, prefix: &str) -> Vec<MenuItem> {
    groups::COLORS
        .iter()
        .enumerate()
        .map(|(at, &color)| {
            let item = MenuItem::item(format!("{prefix}{at}"), groups::color_label(color));
            checked(item, color == current)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(items: &[MenuItem]) -> Vec<&str> {
        items
            .iter()
            .filter_map(|item| match item {
                MenuItem::Item { id, .. } => Some(id.as_str()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn page_section_orders_duplicate_explicitly_without_positional_insert() {
        assert_eq!(
            ids(&page(Some(false), true, true)),
            vec![RELOAD, DUPLICATE, COPY_LINK, MUTE, UNLOAD]
        );
        assert_eq!(
            ids(&page(Some(true), true, false)),
            vec![RELOAD, COPY_LINK, MUTE, UNLOAD]
        );
        assert_eq!(ids(&page(None, false, false)), vec![COPY_LINK]);
    }

    #[test]
    fn unload_is_greyed_out_when_it_would_do_nothing() {
        let is_enabled = |items: Vec<MenuItem>| {
            items.iter().any(
                |item| matches!(item, MenuItem::Item { id, enabled: true, .. } if id == UNLOAD),
            )
        };
        assert!(is_enabled(page(Some(false), true, true)));
        assert!(!is_enabled(page(Some(false), false, true)));
        assert!(is_enabled(unloads_or_closes(true)));
        assert!(!is_enabled(unloads_or_closes(false)));
    }

    #[test]
    fn only_a_favourite_has_keep_tab_warm_checked_while_it_is_on() {
        let is_checked = |items: Vec<MenuItem>| {
            items.into_iter().find_map(|item| match item {
                MenuItem::Item { id, checked, .. } if id == KEEP_WARM => Some(checked),
                _ => None,
            })
        };
        assert_eq!(is_checked(names_favorite(true)), Some(true));
        assert_eq!(is_checked(names_favorite(false)), Some(false));
        assert_eq!(is_checked(names()), None);
    }

    #[test]
    fn color_items_checks_only_current_color() {
        let items = color_items(TabGroupColor::Green, COLOR);
        assert_eq!(items.len(), groups::COLORS.len());
        let checked: Vec<_> = items
            .iter()
            .filter_map(|item| match item {
                MenuItem::Item {
                    id, checked: true, ..
                } => Some(id.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(checked, vec!["color:4"]);
    }
}
