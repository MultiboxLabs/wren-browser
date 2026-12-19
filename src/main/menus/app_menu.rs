// The Windows app menu opened from the top-left Wren button when the platform
// has no system menu bar (`HAS_MAIN_MENU = false`). Built from `main_menu.rs`'s
// command IDs and `front_menu` rules so enabled/checked states stay in sync.

use wren::{Browser, ChromiumCommand as Command, MenuItem};

use super::{
    BACK, CHECK_FOR_UPDATES, CLOSE_TAB, CLOSE_WINDOW, COPY_URL, DUPLICATE_TAB, IMPORT,
    MOVE_TAB_DOWN, MOVE_TAB_UP, NEW_INCOGNITO_WINDOW, NEW_MINI_WREN, NEW_TAB, NEW_WINDOW,
    OPEN_AS_TAB, OPEN_COMMAND_BAR, OPEN_PEEK_TAB, QUIT, RELOAD_UI, RESET_ONBOARDING,
    SHOW_DOWNLOADS, SHOW_SETTINGS, TOGGLE_ADDRESS_BAR, TOGGLE_FULL_SCREEN, TOGGLE_SIDEBAR,
    TOGGLE_UI_DEVTOOLS, default_browser_item, enabled, front_menu, is_allowed, space_item,
};
use crate::app::{State, strings};
use crate::spaces;

const CHROMIUM_PREFIX: &str = "chromium:";

/// Maps a chosen app-menu item ID back to a Chromium command, if it is one.
pub fn chromium_command(id: &str) -> Option<Command> {
    let name = id.strip_prefix(CHROMIUM_PREFIX)?;
    Some(match name {
        "new-split-tab" => Command::NewSplitTab,
        "reopen-closed-tab" => Command::ReopenClosedTab,
        "save-page" => Command::SavePage,
        "qr-code" => Command::QrCode,
        "print" => Command::Print,
        "print-system" => Command::PrintUsingSystemDialog,
        "find" => Command::Find,
        "find-next" => Command::FindNext,
        "find-previous" => Command::FindPrevious,
        "reload" => Command::Reload,
        "force-reload" => Command::ForceReload,
        "stop" => Command::Stop,
        "actual-size" => Command::ActualSize,
        "zoom-in" => Command::ZoomIn,
        "zoom-out" => Command::ZoomOut,
        "cast" => Command::Cast,
        "developer-tools" => Command::DeveloperTools,
        "javascript-console" => Command::JavascriptConsole,
        "inspect-elements" => Command::InspectElements,
        "view-source" => Command::ViewSource,
        "forward" => Command::Forward,
        "home" => Command::Home,
        "history" => Command::History,
        "clear-browsing-data" => Command::ClearBrowsingData,
        "select-next-tab" => Command::SelectNextTab,
        "select-previous-tab" => Command::SelectPreviousTab,
        "mute-site" => Command::MuteSite,
        "group-tab" => Command::GroupTab,
        "close-other-tabs" => Command::CloseOtherTabs,
        "close-tabs-below" => Command::CloseTabsToRight,
        "extensions" => Command::Extensions,
        "password-manager" => Command::PasswordManager,
        "task-manager" => Command::TaskManager,
        _ => return None,
    })
}

/// Builds the Windows app menu for the current window state and active Browser.
pub fn app_menu(state: &State, browser: Option<&Browser>) -> Vec<MenuItem> {
    let front = front_menu(state);
    let updates = state.updates.available();
    let default = state.default_browser.get();
    let app = |id: &str, label: &str| enabled(MenuItem::item(id, label), is_allowed(id, front));
    let cmd = |slug: &str, command: Command, label: &str| {
        let on = !front.blocked
            && browser.is_some_and(|browser| browser.is_chromium_command_enabled(command));
        enabled(
            MenuItem::item(format!("{CHROMIUM_PREFIX}{slug}"), label),
            on,
        )
    };

    let spaces_items: Vec<MenuItem> = spaces::ordered(state)
        .into_iter()
        .map(|(id, name)| {
            let item_id = space_item(id);
            enabled(MenuItem::item(&item_id, name), is_allowed(&item_id, front))
        })
        .collect();

    let tab_submenu = MenuItem::submenu(
        strings::menus::tab::TITLE,
        vec![
            cmd(
                "select-next-tab",
                Command::SelectNextTab,
                strings::menus::app_menu::SELECT_NEXT_TAB,
            ),
            cmd(
                "select-previous-tab",
                Command::SelectPreviousTab,
                strings::menus::app_menu::SELECT_PREVIOUS_TAB,
            ),
            MenuItem::Separator,
            app(OPEN_AS_TAB, strings::menus::file::OPEN_AS_TAB),
            cmd(
                "new-split-tab",
                Command::NewSplitTab,
                strings::menus::app_menu::NEW_SPLIT_TAB,
            ),
            app(DUPLICATE_TAB, strings::menus::tab::DUPLICATE_TAB),
            cmd(
                "mute-site",
                Command::MuteSite,
                strings::menus::app_menu::MUTE_SITE,
            ),
            cmd(
                "group-tab",
                Command::GroupTab,
                strings::menus::app_menu::GROUP_TAB,
            ),
            MenuItem::Separator,
            app(MOVE_TAB_UP, strings::menus::tab::MOVE_TAB_UP),
            app(MOVE_TAB_DOWN, strings::menus::tab::MOVE_TAB_DOWN),
            MenuItem::Separator,
            app(CLOSE_TAB, strings::menus::file::CLOSE_TAB),
            cmd(
                "reopen-closed-tab",
                Command::ReopenClosedTab,
                strings::menus::app_menu::REOPEN_CLOSED_TAB,
            ),
            cmd(
                "close-other-tabs",
                Command::CloseOtherTabs,
                strings::menus::app_menu::CLOSE_OTHER_TABS,
            ),
            cmd(
                "close-tabs-below",
                Command::CloseTabsToRight,
                strings::menus::tab::CLOSE_TABS_BELOW,
            ),
        ],
    );

    let page_submenu = MenuItem::submenu(
        strings::menus::app_menu::PAGE,
        vec![
            app(BACK, strings::menus::history::BACK),
            cmd(
                "forward",
                Command::Forward,
                strings::menus::app_menu::FORWARD,
            ),
            cmd("home", Command::Home, strings::menus::app_menu::HOME),
            MenuItem::Separator,
            cmd("reload", Command::Reload, strings::menus::app_menu::RELOAD),
            cmd(
                "force-reload",
                Command::ForceReload,
                strings::menus::app_menu::FORCE_RELOAD,
            ),
            cmd("stop", Command::Stop, strings::menus::app_menu::STOP),
            MenuItem::Separator,
            cmd("find", Command::Find, strings::menus::app_menu::FIND),
            cmd(
                "find-next",
                Command::FindNext,
                strings::menus::app_menu::FIND_NEXT,
            ),
            cmd(
                "find-previous",
                Command::FindPrevious,
                strings::menus::app_menu::FIND_PREVIOUS,
            ),
            MenuItem::Separator,
            cmd(
                "zoom-in",
                Command::ZoomIn,
                strings::menus::app_menu::ZOOM_IN,
            ),
            cmd(
                "zoom-out",
                Command::ZoomOut,
                strings::menus::app_menu::ZOOM_OUT,
            ),
            cmd(
                "actual-size",
                Command::ActualSize,
                strings::menus::app_menu::ACTUAL_SIZE,
            ),
            MenuItem::Separator,
            app(COPY_URL, strings::menus::edit::COPY_URL),
            cmd(
                "save-page",
                Command::SavePage,
                strings::menus::app_menu::SAVE_PAGE,
            ),
            cmd(
                "qr-code",
                Command::QrCode,
                strings::menus::app_menu::QR_CODE,
            ),
            cmd("cast", Command::Cast, strings::menus::app_menu::CAST),
            cmd("print", Command::Print, strings::menus::app_menu::PRINT),
            cmd(
                "print-system",
                Command::PrintUsingSystemDialog,
                strings::menus::app_menu::PRINT_USING_SYSTEM_DIALOG,
            ),
        ],
    );

    let history_submenu = MenuItem::submenu(
        strings::menus::app_menu::HISTORY_AND_DATA,
        vec![
            cmd(
                "history",
                Command::History,
                strings::menus::app_menu::HISTORY,
            ),
            app(SHOW_DOWNLOADS, strings::menus::window::DOWNLOADS),
            cmd(
                "extensions",
                Command::Extensions,
                strings::menus::app_menu::EXTENSIONS,
            ),
            cmd(
                "password-manager",
                Command::PasswordManager,
                strings::menus::app_menu::PASSWORD_MANAGER,
            ),
            cmd(
                "task-manager",
                Command::TaskManager,
                strings::menus::app_menu::TASK_MANAGER,
            ),
            MenuItem::Separator,
            cmd(
                "clear-browsing-data",
                Command::ClearBrowsingData,
                strings::menus::app_menu::CLEAR_BROWSING_DATA,
            ),
        ],
    );

    let mut developer_items = vec![
        cmd(
            "developer-tools",
            Command::DeveloperTools,
            strings::menus::app_menu::DEVELOPER_TOOLS,
        ),
        cmd(
            "javascript-console",
            Command::JavascriptConsole,
            strings::menus::app_menu::JAVASCRIPT_CONSOLE,
        ),
        cmd(
            "inspect-elements",
            Command::InspectElements,
            strings::menus::app_menu::INSPECT_ELEMENTS,
        ),
        cmd(
            "view-source",
            Command::ViewSource,
            strings::menus::app_menu::VIEW_SOURCE,
        ),
    ];
    if cfg!(debug_assertions) {
        developer_items.extend([
            MenuItem::Separator,
            MenuItem::item(TOGGLE_UI_DEVTOOLS, "Toggle UI Devtools"),
            MenuItem::item(RELOAD_UI, "Reload UI"),
            MenuItem::item(OPEN_PEEK_TAB, "Open Peek Tab"),
            MenuItem::item(RESET_ONBOARDING, "Reset Onboarding"),
        ]);
    }
    let developer_submenu = MenuItem::submenu(strings::menus::app_menu::DEVELOPER, developer_items);

    let mut items = vec![
        app(NEW_TAB, strings::menus::file::NEW_TAB),
        app(OPEN_COMMAND_BAR, strings::menus::file::OPEN_COMMAND_BAR),
        app(NEW_WINDOW, strings::menus::file::NEW_WINDOW),
        app(
            NEW_INCOGNITO_WINDOW,
            strings::menus::file::NEW_INCOGNITO_WINDOW,
        ),
        app(NEW_MINI_WREN, strings::menus::file::NEW_MINI_WREN),
        MenuItem::Separator,
        app(TOGGLE_SIDEBAR, strings::menus::view::TOGGLE_SIDEBAR),
        app(TOGGLE_ADDRESS_BAR, strings::menus::view::TOGGLE_ADDRESS_BAR),
        app(TOGGLE_FULL_SCREEN, strings::menus::view::TOGGLE_FULL_SCREEN),
        MenuItem::Separator,
    ];
    if !spaces_items.is_empty() {
        items.push(MenuItem::submenu(
            strings::menus::spaces::TITLE,
            spaces_items,
        ));
    }
    items.extend([
        tab_submenu,
        page_submenu,
        history_submenu,
        developer_submenu,
        MenuItem::Separator,
        app(IMPORT, strings::menus::app::IMPORT),
        default_browser_item(default),
        app(SHOW_SETTINGS, strings::menus::app::SETTINGS),
        enabled(
            MenuItem::item(CHECK_FOR_UPDATES, strings::menus::app::CHECK_FOR_UPDATES),
            updates,
        ),
        MenuItem::Separator,
        app(CLOSE_WINDOW, strings::menus::file::CLOSE_WINDOW),
        MenuItem::item(QUIT, strings::menus::app::QUIT),
    ]);
    items
}
