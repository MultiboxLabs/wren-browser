// The menus in the main menu, from the app's own to Help, and the
// development menu of a development build.

use wren::{ChromiumCommand as Command, DefaultBrowserState, MenuItem, MenuRole, QuitWarningState};

use super::default_browser_item;
use crate::app::strings;
use crate::db::SpaceId;
use crate::features::commands::{FixedCommand, space_item};
use crate::menus::enabled;

fn item(command: FixedCommand, label: &str) -> MenuItem {
    MenuItem::item(command.id(), label)
}

// File: new windows and tabs, closing them, and saving, sharing and
// printing the page.
pub(super) fn file_menu() -> MenuItem {
    MenuItem::submenu(
        strings::menus::file::TITLE,
        vec![
            // A window of spaces, on the key window's space, or the one
            // used last (`windows::new_window`).
            item(FixedCommand::NewWindow, strings::menus::file::NEW_WINDOW),
            // The off-the-record side of the key window's profile, in a
            // window of its own that shows only it.
            item(
                FixedCommand::NewIncognitoWindow,
                strings::menus::file::NEW_INCOGNITO_WINDOW,
            ),
            // An empty Mini Wren (windows/mini_wren/from_apps.rs).
            item(
                FixedCommand::NewMiniWren,
                strings::menus::file::NEW_MINI_WREN,
            ),
            // The app's own, not Chromium's: both open the page's
            // omnibox, which opens what is chosen in a new tab at the
            // top of the sidebar's list, or in the active tab. Chromium's
            // New Tab page is never shown.
            item(FixedCommand::NewTab, strings::menus::file::NEW_TAB),
            item(
                FixedCommand::OpenCommandBar,
                strings::menus::file::OPEN_COMMAND_BAR,
            ),
            // A Mini Wren's page to a tab, as its toolbar's Open button
            // does, or the peek shown to a tab of the list, as its
            // Open as Tab button does; greyed out otherwise (`allowed`).
            item(FixedCommand::OpenAsTab, strings::menus::file::OPEN_AS_TAB),
            MenuItem::chromium(Command::NewSplitTab),
            MenuItem::Separator,
            // The app's own: the last tab closes the space's Browser, and
            // with no tab, the window.
            item(FixedCommand::CloseTab, strings::menus::file::CLOSE_TAB),
            // The app's own, so the close button's path is taken: the
            // last window closes the app.
            item(
                FixedCommand::CloseWindow,
                strings::menus::file::CLOSE_WINDOW,
            ),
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
            item(
                FixedCommand::ToggleSidebar,
                strings::menus::view::TOGGLE_SIDEBAR,
            ),
            // Atop the sidebar or atop the page, in every window, as
            // Address Bar in Settings is.
            item(
                FixedCommand::ToggleAddressBar,
                strings::menus::view::TOGGLE_ADDRESS_BAR,
            ),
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
            item(FixedCommand::Back, strings::menus::history::BACK),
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
            item(
                FixedCommand::SelectNextTab,
                strings::menus::chromium::SELECT_NEXT_TAB,
            ),
            item(
                FixedCommand::SelectPreviousTab,
                strings::menus::chromium::SELECT_PREVIOUS_TAB,
            ),
            MenuItem::Separator,
            // The app's own, as the sidebar's Duplicate is: the copy
            // stays in the background, and a split is copied whole
            // (`tabs::duplicate`).
            item(
                FixedCommand::DuplicateTab,
                strings::menus::tab::DUPLICATE_TAB,
            ),
            MenuItem::chromium(Command::MuteSite),
            MenuItem::chromium(Command::GroupTab),
            MenuItem::Separator,
            // Up and down the sidebar's list, or a stack's rows.
            item(FixedCommand::MoveTabUp, up),
            item(FixedCommand::MoveTabDown, down),
            MenuItem::Separator,
            // TODO: list these again, here and in popup.rs, once the stack layout
            // is finished.
            // Among a stack's rows; greyed out in any other layout.
            // item(
            //     FixedCommand::MoveTabLeft,
            //     strings::menus::tab::MOVE_TAB_LEFT,
            // ),
            // item(
            //     FixedCommand::MoveTabRight,
            //     strings::menus::tab::MOVE_TAB_RIGHT,
            // ),
            // item(
            //     FixedCommand::MoveTabToRowAbove,
            //     strings::menus::tab::MOVE_TAB_TO_ROW_ABOVE,
            // ),
            // item(
            //     FixedCommand::MoveTabToRowBelow,
            //     strings::menus::tab::MOVE_TAB_TO_ROW_BELOW,
            // ),
            // MenuItem::Separator,
            // Beside the others of its row; greyed out as those are.
            // item(FixedCommand::WidenPage, strings::menus::tab::WIDEN_PAGE),
            // item(FixedCommand::NarrowPage, strings::menus::tab::NARROW_PAGE),
            // MenuItem::Separator,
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
            item(
                FixedCommand::CheckForUpdates,
                strings::menus::app::CHECK_FOR_UPDATES,
            ),
            updates,
        ),
        MenuItem::Separator,
        // The Settings window (settings/window.rs), not
        // chrome://settings.
        enabled(
            item(FixedCommand::ShowSettings, strings::menus::app::SETTINGS),
            windows,
        ),
        default_browser_item(default),
        // wren://migrate, in a tab of the window the user browses in.
        enabled(
            item(FixedCommand::Import, strings::menus::app::IMPORT),
            windows,
        ),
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
            id: FixedCommand::ToggleQuitWarning.id().into(),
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
            item(FixedCommand::ToggleUiDevtools, "Toggle UI Devtools"),
            item(FixedCommand::ReloadUi, "Reload UI"),
            // Every window, Browser and tab, live (visualiser.rs).
            item(FixedCommand::ShowVisualiser, "Browser Visualiser"),
            // A peek in front of the active tab, whatever it is
            // (`peeks::open`).
            item(FixedCommand::OpenPeekTab, "Open Peek Tab"),
            // Quits, so the next run starts with onboarding
            // (`onboarding::reset`).
            item(FixedCommand::ResetOnboarding, "Reset Onboarding"),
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
