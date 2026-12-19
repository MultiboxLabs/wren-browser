// The main menu: the system's items, Chromium's commands, and the app's own,
// which reach `App::menu_command` by their IDs here (app/commands.rs). It is
// set again as what it lists changes, with its keys (shortcuts/list.rs), and
// its items for the window in front are greyed out as that window allows.

use wren::{
    ChromiumCommand as Command, DefaultBrowser, DefaultBrowserState, MainThread, MenuItem,
    MenuRole, QuitWarningState,
};

use super::{enabled, set_icon_menu};
use crate::app::{State, strings};
use crate::db::SpaceId;
use crate::peeks;
use crate::platform;
use crate::shortcuts;
use crate::spaces;
use crate::tabs;
use crate::windows::Kind;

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

/// What the window in front allows of the items that act on it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Front {
    /// It switches spaces: any window but one on a profile.
    pub switching: bool,
    /// One of Chromium's dialogs blocks it (`BrowserWindow::is_blocked`).
    pub blocked: bool,
    /// The window in use is a Mini Wren, whose page Open as Tab moves; not
    /// one on the New Tab page, which is no page to move.
    pub mini_wren: bool,
    /// The window in use shows a peek, which Open as Tab expands and Escape
    /// closes.
    pub peek: bool,
    /// Go Back does something in the active tab of the window in use
    /// (`tabs::back::can_go_back`).
    pub back: bool,
}

// The app's items a dialog over the window in front greys out, as Chrome
// blocks its window: what changes its tabs, its spaces or the window. New
// Window and Quit stay, and Wren greys out Chromium's commands itself.
const BLOCKED: [&str; 7] = [
    NEW_TAB,
    OPEN_COMMAND_BAR,
    CLOSE_TAB,
    CLOSE_WINDOW,
    DUPLICATE_TAB,
    MOVE_TAB_UP,
    MOVE_TAB_DOWN,
];

/// Sets the main menu again, for its Spaces menu to list the spaces as
/// they are now; or onboarding's, while it is open. The app icon's menu
/// follows onboarding too.
pub fn update_main_menu(state: &State, mt: MainThread) {
    let onboarding = state.onboarding.borrow().is_some();
    set_icon_menu(mt, onboarding);
    if onboarding {
        return set_onboarding_menu(state, mt, state.default_browser.get());
    }
    let front = front_menu(state);
    state.menu_front.set(front);
    let updates = state.updates.available();
    let default = state.default_browser.get();
    set_main_menu(state, mt, &spaces::ordered(state), front, updates, default);
}

/// Greys out the main menu's items the window in front does not allow,
/// and brings them back once one that does is in front, or it does
/// again: switching spaces, which a window on a profile never does, and
/// the items for its tabs and spaces, which a dialog over it blocks.
pub fn update_front_menu(state: &State, mt: MainThread) {
    if state.onboarding.borrow().is_some() {
        return;
    }
    let front = front_menu(state);
    if state.menu_front.replace(front) != front {
        enable_front(mt, &spaces::ordered(state), front);
    }
}

// What the window in front allows of the main menu.
pub(super) fn front_menu(state: &State) -> Front {
    let window = state.windows.last_used(Kind::Tabbed);
    Front {
        switching: !window
            .as_ref()
            .is_some_and(|window| window.is_profile_window()),
        blocked: window.is_some_and(|window| window.is_blocked()),
        mini_wren: state
            .windows
            .active(Kind::Any)
            .is_some_and(|window| window.is_mini_wren() && !window.is_on_new_tab_page()),
        peek: state
            .windows
            .active(Kind::Tabbed)
            .and_then(|window| window.browser())
            .and_then(|browser| peeks::active(state, &browser))
            .is_some(),
        // The window in use alone, a Mini Wren too: none while a window of
        // no Browser, such as Settings, is key (app/commands.rs).
        back: state.windows.active(Kind::Any).is_some_and(|window| {
            window
                .browser()
                .and_then(|browser| browser.active_tab())
                .is_some_and(|tab| tabs::back::can_go_back(&window, tab))
        }),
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
        tab_menu(),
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

// File: new windows and tabs, closing them, and saving, sharing and
// printing the page.
fn file_menu() -> MenuItem {
    MenuItem::submenu(
        strings::menus::file::TITLE,
        vec![
            // A window of spaces, on the key window's space, or the one
            // used last (`windows::new_window`).
            MenuItem::item(NEW_WINDOW, strings::menus::file::NEW_WINDOW),
            // The off-the-record side of the key window's profile, in a
            // window of its own that shows only it.
            MenuItem::item(
                NEW_INCOGNITO_WINDOW,
                strings::menus::file::NEW_INCOGNITO_WINDOW,
            ),
            // An empty Mini Wren (windows/mini_wren/from_apps.rs).
            MenuItem::item(NEW_MINI_WREN, strings::menus::file::NEW_MINI_WREN),
            // The app's own, not Chromium's: both open the page's
            // omnibox, which opens what is chosen in a new tab at the
            // top of the sidebar's list, or in the active tab. Chromium's
            // New Tab page is never shown.
            MenuItem::item(NEW_TAB, strings::menus::file::NEW_TAB),
            MenuItem::item(OPEN_COMMAND_BAR, strings::menus::file::OPEN_COMMAND_BAR),
            // A Mini Wren's page to a tab, as its toolbar's Open button
            // does, or the peek shown to a tab of the list, as its
            // Open as Tab button does; greyed out otherwise (`allowed`).
            MenuItem::item(OPEN_AS_TAB, strings::menus::file::OPEN_AS_TAB),
            MenuItem::chromium(Command::NewSplitTab),
            MenuItem::Separator,
            // The app's own: the last tab closes the space's Browser, and
            // with no tab, the window.
            MenuItem::item(CLOSE_TAB, strings::menus::file::CLOSE_TAB),
            // The app's own, so the close button's path is taken: the
            // last window closes the app.
            MenuItem::item(CLOSE_WINDOW, strings::menus::file::CLOSE_WINDOW),
            MenuItem::Separator,
            MenuItem::chromium(Command::ReopenClosedTab),
            MenuItem::Separator,
            MenuItem::chromium(Command::SavePage),
            // Its bubble hangs off the page info button, as Chrome's off the
            // address field.
            MenuItem::chromium(Command::QrCode),
            MenuItem::Separator,
            MenuItem::chromium(Command::Print),
            MenuItem::chromium(Command::PrintUsingSystemDialog),
        ],
    )
}

// View: the window's sidebar and address bar, and Chromium's for the page.
fn view_menu() -> MenuItem {
    MenuItem::submenu(
        strings::menus::view::TITLE,
        vec![
            MenuItem::item(TOGGLE_SIDEBAR, strings::menus::view::TOGGLE_SIDEBAR),
            // Atop the sidebar or atop the page, in every window, as
            // Address Bar in Settings is.
            MenuItem::item(TOGGLE_ADDRESS_BAR, strings::menus::view::TOGGLE_ADDRESS_BAR),
            MenuItem::Separator,
            MenuItem::chromium(Command::Reload),
            MenuItem::chromium(Command::ForceReload),
            MenuItem::chromium(Command::Stop),
            MenuItem::Separator,
            MenuItem::chromium(Command::ActualSize),
            MenuItem::chromium(Command::ZoomIn),
            MenuItem::chromium(Command::ZoomOut),
            MenuItem::Separator,
            // Its bubble hangs off the page info button, as Chrome's off its
            // toolbar.
            MenuItem::chromium(Command::Cast),
            MenuItem::Separator,
            MenuItem::chromium(Command::DeveloperTools),
            MenuItem::chromium(Command::JavascriptConsole),
            MenuItem::chromium(Command::InspectElements),
            MenuItem::chromium(Command::ViewSource),
            MenuItem::Separator,
            MenuItem::role(MenuRole::ToggleFullScreen),
        ],
    )
}

// Spaces: an item for each of `spaces`, which brings it forward in the
// window in front.
fn spaces_menu(spaces: &[(SpaceId, String)]) -> MenuItem {
    let items = spaces
        .iter()
        .map(|(id, name)| MenuItem::item(space_item(*id), name.clone()))
        .collect();
    MenuItem::submenu(strings::menus::spaces::TITLE, items)
}

// History: going back and forward, and the history kept.
fn history_menu() -> MenuItem {
    MenuItem::submenu(
        strings::menus::history::TITLE,
        vec![
            // The app's own: with nothing to go back to, it closes the
            // active tab and returns to the tab that opened it
            // (tabs/back.rs).
            MenuItem::item(BACK, strings::menus::history::BACK),
            MenuItem::chromium(Command::Forward),
            MenuItem::chromium(Command::Home),
            MenuItem::Separator,
            MenuItem::chromium(Command::History),
            MenuItem::chromium(Command::ClearBrowsingData),
        ],
    )
}

// Tab: the active tab, and its place in the sidebar.
fn tab_menu() -> MenuItem {
    MenuItem::submenu(
        strings::menus::tab::TITLE,
        vec![
            MenuItem::chromium(Command::SelectNextTab),
            MenuItem::chromium(Command::SelectPreviousTab),
            MenuItem::Separator,
            // The app's own, as the sidebar's Duplicate is: the copy
            // stays in the background, and a split is copied whole
            // (`tabs::duplicate`).
            MenuItem::item(DUPLICATE_TAB, strings::menus::tab::DUPLICATE_TAB),
            MenuItem::chromium(Command::MuteSite),
            MenuItem::chromium(Command::GroupTab),
            MenuItem::Separator,
            // Up and down the sidebar's list.
            MenuItem::item(MOVE_TAB_UP, strings::menus::tab::MOVE_TAB_UP),
            MenuItem::item(MOVE_TAB_DOWN, strings::menus::tab::MOVE_TAB_DOWN),
            MenuItem::Separator,
            MenuItem::chromium(Command::CloseOtherTabs),
            // The tabs after it are below it in the sidebar.
            MenuItem::Chromium {
                command: Command::CloseTabsToRight,
                label: Some(strings::menus::tab::CLOSE_TABS_BELOW.into()),
                enabled: true,
            },
        ],
    )
}

// The app's own menu, Wren, with Quit; Check for Updates… is greyed out
// unless `updates`, and Settings… and Import unless `windows`, a window
// answering them.
fn app_menu(
    updates: bool,
    windows: bool,
    default: Option<DefaultBrowserState>,
    warning: Option<QuitWarningState>,
) -> MenuItem {
    let mut items = vec![
        MenuItem::role(MenuRole::About),
        // Below About, as the platform's apps have it.
        enabled(
            MenuItem::item(CHECK_FOR_UPDATES, strings::menus::app::CHECK_FOR_UPDATES),
            updates,
        ),
        MenuItem::Separator,
        // The Settings window (settings/window.rs), not
        // chrome://settings.
        enabled(
            MenuItem::item(SHOW_SETTINGS, strings::menus::app::SETTINGS),
            windows,
        ),
        default_browser_item(default),
        // wren://migrate, in a tab of the window the user browses in.
        enabled(MenuItem::item(IMPORT, strings::menus::app::IMPORT), windows),
        MenuItem::Separator,
        system(MenuRole::Services, None, vec![]),
        MenuItem::Separator,
        MenuItem::role(MenuRole::Hide),
        MenuItem::role(MenuRole::HideOthers),
        MenuItem::role(MenuRole::ShowAll),
        MenuItem::Separator,
    ];
    if let Some(warning) = warning {
        // Chrome's, above Quit: whether ⌘Q asks first
        // (ipc/quit.rs). Policy may set it.
        items.push(MenuItem::Item {
            id: TOGGLE_QUIT_WARNING.into(),
            label: strings::menus::app::WARN_BEFORE_QUITTING.into(),
            enabled: !warning.managed,
            checked: warning.on,
        });
    }
    items.push(MenuItem::role(MenuRole::Quit));
    MenuItem::submenu(strings::common::app::NAME, items)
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

// Greys out the items `front` does not allow.
fn allow(items: &mut [MenuItem], front: Front) {
    for item in items {
        match item {
            MenuItem::Submenu { items, .. } => allow(items, front),
            MenuItem::Item { id, enabled, .. } if acts_on_front(id) => {
                *enabled = allowed(id, front);
            }
            _ => {}
        }
    }
}

// Moves the items that act on the window in front out of `items`, into
// `taken`.
fn take_front_items(items: Vec<MenuItem>, taken: &mut Vec<MenuItem>) {
    for item in items {
        match item {
            MenuItem::Submenu { items, .. } => take_front_items(items, taken),
            MenuItem::Item { ref id, .. } if acts_on_front(id) => taken.push(item),
            _ => {}
        }
    }
}

/// Whether the main menu shows the app's item `id` enabled while `front`
/// is the window in front, or would: its key does nothing where the item
/// is greyed out, as the item's click can't.
pub fn is_allowed(id: &str, front: Front) -> bool {
    !acts_on_front(id) || allowed(id, front)
}

// Whether item `id` acts on the window in front, which allows it or not.
fn acts_on_front(id: &str) -> bool {
    id.starts_with(SPACE)
        || BLOCKED.contains(&id)
        || id == OPEN_AS_TAB
        || id == CLOSE_PEEK
        || id == BACK
}

// Whether `front` allows item `id`, one that acts on it. A window on a
// profile never switches spaces, only a Mini Wren's page or a peek opens as
// a tab, and Back is greyed out where it would do nothing.
fn allowed(id: &str, front: Front) -> bool {
    if id == OPEN_AS_TAB {
        return front.mini_wren || front.peek;
    }
    if id == CLOSE_PEEK {
        return front.peek && !front.blocked;
    }
    if id == BACK {
        return front.back && !front.blocked;
    }
    !front.blocked && (front.switching || !id.starts_with(SPACE))
}

/// The ID of space `id`'s item.
pub fn space_item(id: SpaceId) -> String {
    format!("{SPACE}{id}")
}

// Edit, with the items the system's editing lacks: `after_copy`, and `after`
// at its end.
fn edit_menu(after_copy: Vec<MenuItem>, after: Vec<MenuItem>) -> MenuItem {
    let items = [
        MenuItem::role(MenuRole::Undo),
        MenuItem::role(MenuRole::Redo),
        MenuItem::Separator,
        MenuItem::role(MenuRole::Cut),
        MenuItem::role(MenuRole::Copy),
    ]
    .into_iter()
    .chain(after_copy)
    .chain([
        MenuItem::role(MenuRole::Paste),
        MenuItem::role(MenuRole::PasteAndMatchStyle),
        MenuItem::role(MenuRole::Delete),
        MenuItem::role(MenuRole::SelectAll),
    ])
    .chain(after)
    .collect();
    MenuItem::submenu(strings::menus::edit::TITLE, items)
}

// The system's Window menu, with `after_minimize` after Minimize.
fn window_menu(after_minimize: Vec<MenuItem>) -> MenuItem {
    let items = [MenuItem::role(MenuRole::Minimize)]
        .into_iter()
        .chain(after_minimize)
        .chain([
            MenuItem::Separator,
            MenuItem::role(MenuRole::BringAllToFront),
        ])
        .collect();
    system(MenuRole::Window, None, items)
}

fn help_menu() -> MenuItem {
    system(MenuRole::Help, Some(strings::menus::help::TITLE), vec![])
}

// For working on the app, in a development build only.
fn development_menu() -> MenuItem {
    MenuItem::submenu(
        "DEVELOPMENT",
        vec![
            MenuItem::item(TOGGLE_UI_DEVTOOLS, "Toggle UI Devtools"),
            MenuItem::item(RELOAD_UI, "Reload UI"),
            // A peek in front of the active tab, whatever it is
            // (`peeks::open`).
            MenuItem::item(OPEN_PEEK_TAB, "Open Peek Tab"),
            // Quits, so the next run starts with onboarding
            // (`onboarding::reset`).
            MenuItem::item(RESET_ONBOARDING, "Reset Onboarding"),
        ],
    )
}

// One of the system's own submenus.
fn system(role: MenuRole, label: Option<&str>, items: Vec<MenuItem>) -> MenuItem {
    MenuItem::Submenu {
        label: label.map(Into::into),
        role,
        items,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    fn base_front() -> Front {
        Front {
            switching: true,
            blocked: false,
            mini_wren: false,
            peek: false,
            back: false,
        }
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

    #[test]
    fn is_allowed_gates_front_window_items() {
        let normal = base_front();
        assert!(!is_allowed(OPEN_AS_TAB, normal));
        assert!(!is_allowed(CLOSE_PEEK, normal));
        assert!(!is_allowed(BACK, normal));
        assert!(is_allowed(&format!("{SPACE}1"), normal));
        for id in BLOCKED {
            assert!(is_allowed(id, normal), "{id} should be allowed");
        }
        assert!(is_allowed(NEW_WINDOW, normal));

        let mini = Front {
            mini_wren: true,
            ..normal
        };
        assert!(is_allowed(OPEN_AS_TAB, mini));
        assert!(!is_allowed(CLOSE_PEEK, mini));

        let peek = Front {
            peek: true,
            back: true,
            ..normal
        };
        assert!(is_allowed(OPEN_AS_TAB, peek));
        assert!(is_allowed(CLOSE_PEEK, peek));
        assert!(is_allowed(BACK, peek));

        let profile_window = Front {
            switching: false,
            ..normal
        };
        assert!(!is_allowed(&format!("{SPACE}1"), profile_window));
        for id in BLOCKED {
            assert!(is_allowed(id, profile_window));
        }

        let blocked = Front {
            blocked: true,
            peek: true,
            back: true,
            mini_wren: false,
            switching: true,
        };
        assert!(is_allowed(OPEN_AS_TAB, blocked));
        assert!(!is_allowed(CLOSE_PEEK, blocked));
        assert!(!is_allowed(BACK, blocked));
        assert!(!is_allowed(&format!("{SPACE}1"), blocked));
        for id in BLOCKED {
            assert!(!is_allowed(id, blocked), "{id} should be blocked");
        }
        assert!(is_allowed(NEW_WINDOW, blocked));
    }
}
