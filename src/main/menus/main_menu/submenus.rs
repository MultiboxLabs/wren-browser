// The menus in the main menu, from the app's own to Help, and the
// development menu of a development build.

use wren::{ChromiumCommand as Command, DefaultBrowserState, MenuItem, MenuRole, QuitWarningState};

use super::{
    BACK, CHECK_FOR_UPDATES, CLOSE_TAB, CLOSE_WINDOW, DUPLICATE_TAB, IMPORT, MOVE_TAB_DOWN,
    MOVE_TAB_LEFT, MOVE_TAB_RIGHT, MOVE_TAB_TO_ROW_ABOVE, MOVE_TAB_TO_ROW_BELOW, MOVE_TAB_UP,
    NARROW_PAGE, NEW_INCOGNITO_WINDOW, NEW_MINI_WREN, NEW_TAB, NEW_WINDOW, OPEN_AS_TAB,
    OPEN_COMMAND_BAR, OPEN_PEEK_TAB, RELOAD_UI, RESET_ONBOARDING, SELECT_NEXT_TAB,
    SELECT_PREVIOUS_TAB, SHOW_SETTINGS, TOGGLE_ADDRESS_BAR, TOGGLE_QUIT_WARNING, TOGGLE_SIDEBAR,
    TOGGLE_UI_DEVTOOLS, WIDEN_PAGE, default_browser_item, space_item,
};
use crate::app::strings;
use crate::db::SpaceId;
use crate::menus::enabled;

// File: new windows and tabs, closing them, and saving, sharing and
// printing the page.
pub(super) fn file_menu() -> MenuItem {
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
pub(super) fn view_menu() -> MenuItem {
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
pub(super) fn spaces_menu(spaces: &[(SpaceId, String)]) -> MenuItem {
    let items = spaces
        .iter()
        .map(|(id, name)| MenuItem::item(space_item(*id), name.clone()))
        .collect();
    MenuItem::submenu(strings::menus::spaces::TITLE, items)
}

// History: going back and forward, and the history kept.
pub(super) fn history_menu() -> MenuItem {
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

// Tab: the active tab, and its place in the sidebar, or in a window laid out
// with its pages in `rows`, the rows above and below its own.
pub(super) fn tab_menu(rows: bool) -> MenuItem {
    let (up, down) = if rows {
        (
            strings::menus::tab::ROW_ABOVE,
            strings::menus::tab::ROW_BELOW,
        )
    } else {
        (
            strings::menus::tab::MOVE_TAB_UP,
            strings::menus::tab::MOVE_TAB_DOWN,
        )
    };
    MenuItem::submenu(
        strings::menus::tab::TITLE,
        vec![
            // The app's own, as a stack's go round the active tab's row
            // alone. In any other layout, they are Chromium's.
            MenuItem::item(SELECT_NEXT_TAB, strings::menus::chromium::SELECT_NEXT_TAB),
            MenuItem::item(
                SELECT_PREVIOUS_TAB,
                strings::menus::chromium::SELECT_PREVIOUS_TAB,
            ),
            MenuItem::Separator,
            // The app's own, as the sidebar's Duplicate is: the copy
            // stays in the background, and a split is copied whole
            // (`tabs::duplicate`).
            MenuItem::item(DUPLICATE_TAB, strings::menus::tab::DUPLICATE_TAB),
            MenuItem::chromium(Command::MuteSite),
            MenuItem::chromium(Command::GroupTab),
            MenuItem::Separator,
            // Up and down the sidebar's list, or a stack's rows.
            MenuItem::item(MOVE_TAB_UP, up),
            MenuItem::item(MOVE_TAB_DOWN, down),
            MenuItem::Separator,
            // Among a stack's rows; greyed out in any other layout.
            MenuItem::item(MOVE_TAB_LEFT, strings::menus::tab::MOVE_TAB_LEFT),
            MenuItem::item(MOVE_TAB_RIGHT, strings::menus::tab::MOVE_TAB_RIGHT),
            MenuItem::item(
                MOVE_TAB_TO_ROW_ABOVE,
                strings::menus::tab::MOVE_TAB_TO_ROW_ABOVE,
            ),
            MenuItem::item(
                MOVE_TAB_TO_ROW_BELOW,
                strings::menus::tab::MOVE_TAB_TO_ROW_BELOW,
            ),
            MenuItem::Separator,
            // Beside the others of its row; greyed out as those are.
            MenuItem::item(WIDEN_PAGE, strings::menus::tab::WIDEN_PAGE),
            MenuItem::item(NARROW_PAGE, strings::menus::tab::NARROW_PAGE),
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
pub(super) fn app_menu(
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
        // (quit_warning.rs). Policy may set it.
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

// Edit, with the items the system's editing lacks: `after_copy`, and `after`
// at its end.
pub(super) fn edit_menu(after_copy: Vec<MenuItem>, after: Vec<MenuItem>) -> MenuItem {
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
pub(super) fn window_menu(after_minimize: Vec<MenuItem>) -> MenuItem {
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

pub(super) fn help_menu() -> MenuItem {
    system(MenuRole::Help, Some(strings::menus::help::TITLE), vec![])
}

// For working on the app, in a development build only.
pub(super) fn development_menu() -> MenuItem {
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
