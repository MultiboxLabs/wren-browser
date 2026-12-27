// A space's menu, in the sidebar's space switcher. All of it is the page's
// to do, as it has the pickers, the name's field and the Library, and asks
// before a space is deleted; the page then calls spaces.rs with the change.

use serde::Serialize;
use ts_rs::TS;
use wren::MenuItem;

use crate::app::strings;

pub const CHANGE_ICON: &str = "change-space-icon";
pub const RENAME: &str = "rename-space";
pub const EDIT_THEME: &str = "edit-space-theme";
pub const MANAGE: &str = "manage-spaces";
pub const DELETE: &str = "delete-space";

/// The items of a space's menu, the same for every space.
/// What the user chose from a space's menu, each the page's to do.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum SpaceMenuChoice {
    ChangeIcon,
    Rename,
    EditTheme,
    Manage,
    Delete,
}

/// The choice the item of an ID is.
pub fn space_menu_choice(id: &str) -> Option<SpaceMenuChoice> {
    Some(match id {
        CHANGE_ICON => SpaceMenuChoice::ChangeIcon,
        RENAME => SpaceMenuChoice::Rename,
        EDIT_THEME => SpaceMenuChoice::EditTheme,
        MANAGE => SpaceMenuChoice::Manage,
        DELETE => SpaceMenuChoice::Delete,
        _ => return None,
    })
}

pub fn space_menu_items() -> Vec<MenuItem> {
    vec![
        MenuItem::item(CHANGE_ICON, strings::menus::space::CHANGE_ICON),
        MenuItem::item(RENAME, strings::menus::space::RENAME),
        MenuItem::item(EDIT_THEME, strings::menus::space::EDIT_THEME),
        MenuItem::Separator,
        MenuItem::item(MANAGE, strings::menus::space::MANAGE),
        MenuItem::Separator,
        MenuItem::item(DELETE, strings::menus::space::DELETE),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_item_is_a_choice_of_its_own() {
        let mut choices = Vec::new();
        for item in space_menu_items() {
            if let MenuItem::Item { id, .. } = item {
                let choice = space_menu_choice(&id).unwrap();
                assert!(!choices.contains(&choice));
                choices.push(choice);
            }
        }
        assert_eq!(space_menu_choice("unknown"), None);
    }

    #[test]
    fn lists_editing_then_managing_then_deleting() {
        let ids: Vec<Option<String>> = space_menu_items()
            .into_iter()
            .map(|item| match item {
                MenuItem::Item { id, .. } => Some(id),
                _ => None,
            })
            .collect();
        let expected = [
            Some(CHANGE_ICON),
            Some(RENAME),
            Some(EDIT_THEME),
            None,
            Some(MANAGE),
            None,
            Some(DELETE),
        ];
        assert_eq!(ids, expected.map(|id| id.map(str::to_owned)));
    }
}
