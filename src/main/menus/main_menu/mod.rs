// The main menu: the system's items, Chromium's commands, and the app's own,
// which reach `App::menu_command` by their IDs here (app/commands.rs). It is
// set again as what it lists changes, with its keys (shortcuts/list.rs), and
// its items for the window in front are greyed out as that window allows.
// Its files:
//
// - mod.rs: the items' IDs, the menu, and setting it;
// - submenus.rs: the menus in it, from the app's menu (macOS's, named for
//   the app) to Help;
// - front.rs: what the window in front allows of it;
// - popup.rs: the main menu as a popup, where there is no menu bar.

mod front;
mod popup;
mod submenus;

use wren::{
    ChromiumCommand as Command, DefaultBrowser, DefaultBrowserState, MainThread, MenuItem,
    MenuRole, QuitWarningState,
};

use super::set_icon_menu;
use crate::app::{State, strings};
use crate::db::SpaceId;
use crate::onboarding;
use crate::platform;
use crate::settings;
use crate::shortcuts;
use crate::spaces;
pub(super) use front::front_menu;
pub use front::{Front, is_allowed, space_item};
use front::{allow, take_front_items};
pub use popup::show_popup;
use submenus::{
    app_menu, development_menu, edit_menu, file_menu, help_menu, history_menu, spaces_menu,
    tab_menu, view_menu, window_menu,
};

pub const NEW_WINDOW: &str = "new-window";
pub const NEW_INCOGNITO_WINDOW: &str = "new-incognito-window";
pub const NEW_MINI_WREN: &str = "new-mini-wren";
pub const NEW_TAB: &str = "new-tab";
pub const OPEN_COMMAND_BAR: &str = "open-command-bar";
pub const OPEN_AS_TAB: &str = "open-as-tab";
pub const CLOSE_TAB: &str = "close-tab";
pub const CLOSE_WINDOW: &str = "close-window";
pub const COPY_URL: &str = "copy-url";
pub const DUPLICATE_TAB: &str = "duplicate-tab";
pub const MOVE_TAB_UP: &str = "move-tab-up";
pub const MOVE_TAB_DOWN: &str = "move-tab-down";
pub const MOVE_TAB_LEFT: &str = "move-tab-left";
pub const MOVE_TAB_RIGHT: &str = "move-tab-right";
pub const MOVE_TAB_TO_ROW_ABOVE: &str = "move-tab-to-row-above";
pub const MOVE_TAB_TO_ROW_BELOW: &str = "move-tab-to-row-below";
pub const SELECT_NEXT_TAB: &str = "select-next-tab";
pub const SELECT_PREVIOUS_TAB: &str = "select-previous-tab";
pub const WIDEN_PAGE: &str = "widen-page";
pub const NARROW_PAGE: &str = "narrow-page";
pub const BACK: &str = "back";
pub const TOGGLE_SIDEBAR: &str = "toggle-sidebar";
pub const TOGGLE_ADDRESS_BAR: &str = "toggle-address-bar";
pub const TOGGLE_FULL_SCREEN: &str = "toggle-full-screen";
pub const QUIT: &str = "quit";
pub const SHOW_DOWNLOADS: &str = "show-downloads";
pub const SHOW_SETTINGS: &str = "show-settings";
pub const SET_DEFAULT_BROWSER: &str = "set-default-browser";
pub const IMPORT: &str = "import";
pub const TOGGLE_UI_DEVTOOLS: &str = "toggle-ui-devtools";
pub const RELOAD_UI: &str = "reload-ui";
pub const TOGGLE_QUIT_WARNING: &str = "toggle-quit-warning";
pub const CHECK_FOR_UPDATES: &str = "check-for-updates";
pub const RESET_ONBOARDING: &str = "reset-onboarding";
pub const OPEN_PEEK_TAB: &str = "open-peek-tab";
/// A space's item is this and the space's ID.
pub const SPACE: &str = "space:";
/// The actions of ⌘1 to ⌘9, which no item shows, are this and the
/// favourite's number, from 1.
pub const FAVORITE: &str = "favorite:";
/// Escape's action in a peek's page, which no item shows.
pub const CLOSE_PEEK: &str = "close-peek";

/// Sets the main menu again, for its Spaces menu to list the spaces as
/// they are now; or onboarding's, while it is open. The app icon's menu
/// follows onboarding too.
pub fn update_main_menu(state: &State, mt: MainThread) {
    let onboarding = onboarding::is_open(state);
    set_icon_menu(mt, onboarding);
    if onboarding {
        return set_onboarding_menu(state, mt, settings::default_browser(state));
    }
    let front = front_menu(state);
    state.menu_front.set(front);
    let updates = state.updates.available();
    let default = settings::default_browser(state);
    set_main_menu(state, mt, &spaces::ordered(state), front, updates, default);
}

/// Greys out the main menu's items the window in front does not allow,
/// and brings them back once one that does is in front, or it does
/// again: switching spaces, which a window on a profile never does, and
/// the items for its tabs and spaces, which a dialog over it blocks.
pub fn update_front_menu(state: &State, mt: MainThread) {
    if onboarding::is_open(state) {
        return;
    }
    let front = front_menu(state);
    if state.menu_front.replace(front) != front {
        enable_front(mt, &spaces::ordered(state), front);
    }
}

// Reads the quit warning state only on platforms that support it.
fn quit_warning_state(mt: MainThread, has_quit_warning: bool) -> Option<QuitWarningState> {
    has_quit_warning.then(|| mt.quit_warning())
}

// Applies the main menu on platforms with a native menu bar, and always
// registers the shortcuts derived from it.
fn apply_main_menu(state: &State, mt: MainThread, menu: &[MenuItem], spaces: &[(SpaceId, String)]) {
    if platform::HAS_MAIN_MENU
        && let Err(error) = mt.set_main_menu(menu)
    {
        eprintln!("Wren took no main menu: {error:?}");
    }
    shortcuts::set_list(state, mt, menu, spaces);
}

// Sets the main menu, whose Spaces menu lists `spaces`, each by its ID and
// name, in the Library's order, with what `front` allows, Check for
// Updates… if `updates`, and Set as Default Browser as `default` has it.
// Set again as the spaces change, as Warn Before Quitting does, and once
// the updater starts.
fn set_main_menu(
    state: &State,
    mt: MainThread,
    spaces: &[(SpaceId, String)],
    front: Front,
    updates: bool,
    default: Option<DefaultBrowserState>,
) {
    let warning = quit_warning_state(mt, platform::HAS_QUIT_WARNING);
    let menu = main_menu(spaces, front, updates, default, warning);
    apply_main_menu(state, mt, &menu, spaces);
}

// Greys out the items the window in front does not allow, or brings them
// back, in place, as it changes.
fn enable_front(mt: MainThread, spaces: &[(SpaceId, String)], front: Front) {
    if !platform::HAS_MAIN_MENU {
        return;
    }
    let mut items = Vec::new();
    take_front_items(main_menu(spaces, front, true, None, None), &mut items);
    for item in items {
        if let Err(error) = mt.update_main_menu_item(&item) {
            eprintln!("Wren could not change a menu item: {error:?}");
        }
    }
}

// Sets the main menu onboarding has (onboarding.rs): the app's, editing
// and the window's, and nothing of the browser's, which is not the user's
// until they are through it.
fn set_onboarding_menu(state: &State, mt: MainThread, default: Option<DefaultBrowserState>) {
    let warning = quit_warning_state(mt, platform::HAS_QUIT_WARNING);
    let menu = onboarding_menu(default, warning);
    apply_main_menu(state, mt, &menu, &[]);
}

fn onboarding_menu(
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

// `updates`: the app has an updater (updates.rs); without one, Check for
// Updates… is greyed out.
fn main_menu(
    spaces: &[(SpaceId, String)],
    front: Front,
    updates: bool,
    default: Option<DefaultBrowserState>,
    warning: Option<QuitWarningState>,
) -> Vec<MenuItem> {
    let mut menu = vec![
        app_menu(updates, true, default, warning),
        file_menu(),
        edit_menu(
            // The active tab's address, with a toast saying so.
            vec![MenuItem::item(COPY_URL, strings::menus::edit::COPY_URL)],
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
            MenuItem::item(SHOW_DOWNLOADS, strings::menus::window::DOWNLOADS),
            MenuItem::chromium(Command::Extensions),
            MenuItem::chromium(Command::PasswordManager),
            MenuItem::chromium(Command::TaskManager),
        ]),
        help_menu(),
    ];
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
        id: SET_DEFAULT_BROWSER.into(),
        label: strings::menus::app::SET_AS_DEFAULT_BROWSER.into(),
        enabled: !is_default && default.is_none_or(|default| default.can_set),
        checked: is_default,
    }
}

#[cfg(test)]
mod tests {
    use super::front::tests::base_front;
    use super::*;
    use crate::db::LayoutMode;
    use crate::windows::Layout;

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
        assert_eq!(label(LayoutMode::Vertical, MOVE_TAB_UP), tab::MOVE_TAB_UP);
        assert_eq!(
            label(LayoutMode::Vertical, MOVE_TAB_DOWN),
            tab::MOVE_TAB_DOWN
        );
        assert_eq!(label(LayoutMode::Stack, MOVE_TAB_UP), tab::ROW_ABOVE);
        assert_eq!(label(LayoutMode::Stack, MOVE_TAB_DOWN), tab::ROW_BELOW);
    }

    #[test]
    fn toggle_quit_warning_is_included_only_when_supported() {
        let on = Some(QuitWarningState {
            on: true,
            managed: false,
        });
        let menu = main_menu(&[], base_front(), true, None, on);
        assert_eq!(
            find_item(&menu, TOGGLE_QUIT_WARNING),
            Some(&MenuItem::Item {
                id: TOGGLE_QUIT_WARNING.into(),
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
            find_item(&managed_menu, TOGGLE_QUIT_WARNING),
            Some(&MenuItem::Item {
                id: TOGGLE_QUIT_WARNING.into(),
                label: strings::menus::app::WARN_BEFORE_QUITTING.into(),
                enabled: false,
                checked: false,
            })
        );

        let unsupported_main = main_menu(&[], base_front(), true, None, None);
        assert_eq!(find_item(&unsupported_main, TOGGLE_QUIT_WARNING), None);

        let unsupported_onboarding = onboarding_menu(None, None);
        assert_eq!(
            find_item(&unsupported_onboarding, TOGGLE_QUIT_WARNING),
            None
        );
    }
}
