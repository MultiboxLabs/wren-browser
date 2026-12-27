// The main menu: pure `Vec<MenuItem>` construction and native menu
// application (`mt.set_main_menu` / `mt.update_main_menu_item`). Front-window
// orchestration and shortcut registration live in `features/commands/`.
// Its files:
//
// - mod.rs: building the main, onboarding and front-update descriptors, and
//   applying them;
// - submenus.rs: the menus in it, from the app's menu (macOS's, named for
//   the app) to Help;
// - popup.rs: the main menu as a popup, where there is no menu bar.

mod popup;
mod submenus;

use wren::{
    ChromiumCommand as Command, DefaultBrowser, DefaultBrowserState, MainThread, MenuItem,
    MenuRole, QuitWarningState,
};

use crate::app::strings;
use crate::db::SpaceId;
use crate::features::commands::{self, FixedCommand, Front};
use crate::platform;
pub use popup::popup_items;
use submenus::{
    app_menu, development_menu, edit_menu, file_menu, help_menu, history_menu, spaces_menu,
    tab_menu, view_menu, window_menu,
};

// Greys out the items `front` does not allow.
fn allow(items: &mut [MenuItem], front: Front) {
    for item in items {
        match item {
            MenuItem::Submenu { items, .. } => allow(items, front),
            MenuItem::Item { id, enabled, .. } if commands::acts_on_front_id(id) => {
                *enabled = commands::is_id_allowed(id, front);
            }
            _ => {}
        }
    }
}

// Moves the items that act on the window in front out of `items`, into `taken`.
fn take_front_items(items: Vec<MenuItem>, taken: &mut Vec<MenuItem>) {
    for item in items {
        match item {
            MenuItem::Submenu { items, .. } => take_front_items(items, taken),
            MenuItem::Item { ref id, .. } if commands::acts_on_front_id(id) => taken.push(item),
            _ => {}
        }
    }
}

/// Installs `menu` as the native menu bar on platforms that have one.
pub fn apply(mt: MainThread, menu: &[MenuItem]) {
    if platform::HAS_MAIN_MENU
        && let Err(error) = mt.set_main_menu(menu)
    {
        eprintln!("Wren took no main menu: {error:?}");
    }
}

/// Updates every front-window menu item in place on platforms with a native
/// menu bar.
pub fn update_front(mt: MainThread, spaces: &[(SpaceId, String)], front: Front) {
    if !platform::HAS_MAIN_MENU {
        return;
    }
    for item in front_items(spaces, front) {
        if let Err(error) = mt.update_main_menu_item(&item) {
            eprintln!("Wren could not change a menu item: {error:?}");
        }
    }
}

// Builds only the front-acting descriptors from the browser submenus, without
// touching the app menu's `updates`/`default`/`warning` items.
fn front_items(spaces: &[(SpaceId, String)], front: Front) -> Vec<MenuItem> {
    let mut submenus = browser_submenus(spaces, front);
    allow(&mut submenus, front);
    let mut items = Vec::new();
    take_front_items(submenus, &mut items);
    items
}

/// Builds onboarding's reduced main menu: the app's, editing and window menus,
/// with no browser commands.
pub fn onboarding_menu(
    default: Option<DefaultBrowserState>,
    warning: Option<QuitWarningState>,
) -> Vec<MenuItem> {
    let mut menu = vec![
        // Check for Updates…, Settings… and Import are greyed out: no
        // window answers them yet.
        app_menu(false, false, default, warning),
        edit_menu(vec![], vec![]),
        window_menu(vec![]),
        help_menu(),
    ];
    if cfg!(debug_assertions) {
        menu.push(development_menu());
    }
    menu
}

// The submenus that hold browser commands (File through Window). None of them
// depends on `updates`, `default` or `warning`.
fn browser_submenus(spaces: &[(SpaceId, String)], front: Front) -> Vec<MenuItem> {
    vec![
        file_menu(),
        edit_menu(
            // The active tab's address, with a toast saying so.
            vec![MenuItem::item(
                FixedCommand::CopyUrl.id(),
                strings::menus::edit::COPY_URL,
            )],
            // Each opens the page's find bar.
            vec![
                MenuItem::Separator,
                MenuItem::chromium(Command::Find),
                MenuItem::chromium(Command::FindNext),
                MenuItem::chromium(Command::FindPrevious),
            ],
        ),
        view_menu(),
        spaces_menu(spaces),
        history_menu(),
        tab_menu(front.layout.rows),
        window_menu(vec![
            MenuItem::role(MenuRole::Zoom),
            MenuItem::Separator,
            // The Library's downloads, not chrome://downloads.
            MenuItem::item(
                FixedCommand::ShowDownloads.id(),
                strings::menus::window::DOWNLOADS,
            ),
            MenuItem::chromium(Command::Extensions),
            MenuItem::chromium(Command::PasswordManager),
            MenuItem::chromium(Command::TaskManager),
        ]),
    ]
}

/// Builds the full main menu: `spaces` in the Spaces menu, items enabled as
/// `front` allows, Check for Updates… enabled if `updates`, Set as Default
/// Browser per `default`, and Warn Before Quitting per `warning`.
pub fn main_menu(
    spaces: &[(SpaceId, String)],
    front: Front,
    updates: bool,
    default: Option<DefaultBrowserState>,
    warning: Option<QuitWarningState>,
) -> Vec<MenuItem> {
    let mut menu = vec![app_menu(updates, true, default, warning)];
    menu.extend(browser_submenus(spaces, front));
    menu.push(help_menu());
    if cfg!(debug_assertions) {
        menu.push(development_menu());
    }
    allow(&mut menu, front);
    menu
}

/// Checks Set as Default Browser, or not, in place, as `default` has it.
pub fn set_default_browser_item(mt: MainThread, default: Option<DefaultBrowserState>) {
    if !platform::HAS_MAIN_MENU {
        return;
    }
    if let Err(error) = mt.update_main_menu_item(&default_browser_item(default)) {
        eprintln!("Wren could not change a menu item: {error:?}");
    }
}

// Asks macOS to make Wren the default browser, which asks the user. Checked
// and greyed out once it is, with nothing left to do; greyed out where
// policy keeps the user from it. Before macOS says, it may be chosen.
pub(super) fn default_browser_item(default: Option<DefaultBrowserState>) -> MenuItem {
    let is_default = default.is_some_and(|default| default.state == DefaultBrowser::Yes);
    MenuItem::Item {
        id: FixedCommand::SetDefaultBrowser.id().into(),
        label: strings::menus::app::SET_AS_DEFAULT_BROWSER.into(),
        enabled: !is_default && default.is_none_or(|default| default.can_set),
        checked: is_default,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::LayoutMode;
    use crate::features::commands::front::tests::base_front;
    use crate::features::windows::Layout;

    fn find_item<'a>(items: &'a [MenuItem], target: &str) -> Option<&'a MenuItem> {
        for item in items {
            match item {
                MenuItem::Item { id, .. } if id == target => return Some(item),
                MenuItem::Submenu { items, .. } => {
                    if let Some(found) = find_item(items, target) {
                        return Some(found);
                    }
                }
                _ => {}
            }
        }
        None
    }

    // They keep their IDs, and so the user's keys for them.
    #[test]
    fn a_stack_moves_between_rows_in_place_of_moving_tabs() {
        let label = |mode, id| {
            let front = Front {
                layout: Layout::of(mode),
                ..base_front()
            };
            match find_item(&main_menu(&[], front, true, None, None), id) {
                Some(MenuItem::Item { label, .. }) => label.clone(),
                _ => panic!("the main menu has no {id}"),
            }
        };
        use strings::menus::tab;
        assert_eq!(
            label(LayoutMode::Vertical, FixedCommand::MoveTabUp.id()),
            tab::MOVE_TAB_UP
        );
        assert_eq!(
            label(LayoutMode::Vertical, FixedCommand::MoveTabDown.id()),
            tab::MOVE_TAB_DOWN
        );
        assert_eq!(
            label(LayoutMode::Stack, FixedCommand::MoveTabUp.id()),
            tab::ROW_ABOVE
        );
        assert_eq!(
            label(LayoutMode::Stack, FixedCommand::MoveTabDown.id()),
            tab::ROW_BELOW
        );
    }

    #[test]
    fn toggle_quit_warning_is_included_only_when_supported() {
        let on = Some(QuitWarningState {
            on: true,
            managed: false,
        });
        let menu = main_menu(&[], base_front(), true, None, on);
        assert_eq!(
            find_item(&menu, FixedCommand::ToggleQuitWarning.id()),
            Some(&MenuItem::Item {
                id: FixedCommand::ToggleQuitWarning.id().into(),
                label: strings::menus::app::WARN_BEFORE_QUITTING.into(),
                enabled: true,
                checked: true,
            })
        );

        let managed = Some(QuitWarningState {
            on: false,
            managed: true,
        });
        let managed_menu = onboarding_menu(None, managed);
        assert_eq!(
            find_item(&managed_menu, FixedCommand::ToggleQuitWarning.id()),
            Some(&MenuItem::Item {
                id: FixedCommand::ToggleQuitWarning.id().into(),
                label: strings::menus::app::WARN_BEFORE_QUITTING.into(),
                enabled: false,
                checked: false,
            })
        );

        let unsupported_main = main_menu(&[], base_front(), true, None, None);
        assert_eq!(
            find_item(&unsupported_main, FixedCommand::ToggleQuitWarning.id()),
            None
        );

        let unsupported_onboarding = onboarding_menu(None, None);
        assert_eq!(
            find_item(
                &unsupported_onboarding,
                FixedCommand::ToggleQuitWarning.id()
            ),
            None
        );
    }

    #[test]
    fn front_items_match_all_front_acting_items_of_main_menu() {
        let spaces = [(1, "Work".to_owned()), (2, "Personal".to_owned())];
        for front in [
            base_front(),
            Front {
                blocked: true,
                switching: false,
                mini_wren: true,
                peek: true,
                back: true,
                layout: Layout::of(LayoutMode::Stack),
            },
        ] {
            let mut from_full = Vec::new();
            take_front_items(main_menu(&spaces, front, false, None, None), &mut from_full);
            assert_eq!(front_items(&spaces, front), from_full);
        }
    }
}
