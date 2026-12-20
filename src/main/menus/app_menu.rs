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

/// Builds the Windows app menu for the current window state and active Browser.
pub fn app_menu(state: &State, browser: Option<&Browser>) -> Vec<MenuItem> {
    let front = front_menu(state);
    let updates = state.updates.available();
    let default = state.default_browser.get();
    let app = |id: &str, label: &str| enabled(MenuItem::item(id, label), is_allowed(id, front));
    // Wren Runtime labels a Chromium command only on macOS, so each has a
    // label of Wren's here.
    let cmd = |command: Command, label: &str| MenuItem::Chromium {
        command,
        label: Some(label.into()),
        enabled: !front.blocked
            && browser.is_some_and(|browser| browser.is_chromium_command_enabled(command)),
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
                Command::SelectNextTab,
                strings::menus::app_menu::SELECT_NEXT_TAB,
            ),
            cmd(
                Command::SelectPreviousTab,
                strings::menus::app_menu::SELECT_PREVIOUS_TAB,
            ),
            MenuItem::Separator,
            app(OPEN_AS_TAB, strings::menus::file::OPEN_AS_TAB),
            cmd(
                Command::NewSplitTab,
                strings::menus::app_menu::NEW_SPLIT_TAB,
            ),
            app(DUPLICATE_TAB, strings::menus::tab::DUPLICATE_TAB),
            cmd(Command::MuteSite, strings::menus::app_menu::MUTE_SITE),
            cmd(Command::GroupTab, strings::menus::app_menu::GROUP_TAB),
            MenuItem::Separator,
            app(MOVE_TAB_UP, strings::menus::tab::MOVE_TAB_UP),
            app(MOVE_TAB_DOWN, strings::menus::tab::MOVE_TAB_DOWN),
            MenuItem::Separator,
            app(CLOSE_TAB, strings::menus::file::CLOSE_TAB),
            cmd(
                Command::ReopenClosedTab,
                strings::menus::app_menu::REOPEN_CLOSED_TAB,
            ),
            cmd(
                Command::CloseOtherTabs,
                strings::menus::app_menu::CLOSE_OTHER_TABS,
            ),
            cmd(
                Command::CloseTabsToRight,
                strings::menus::tab::CLOSE_TABS_BELOW,
            ),
        ],
    );

    let page_submenu = MenuItem::submenu(
        strings::menus::app_menu::PAGE,
        vec![
            app(BACK, strings::menus::history::BACK),
            cmd(Command::Forward, strings::menus::app_menu::FORWARD),
            cmd(Command::Home, strings::menus::app_menu::HOME),
            MenuItem::Separator,
            cmd(Command::Reload, strings::menus::app_menu::RELOAD),
            cmd(Command::ForceReload, strings::menus::app_menu::FORCE_RELOAD),
            cmd(Command::Stop, strings::menus::app_menu::STOP),
            MenuItem::Separator,
            cmd(Command::Find, strings::menus::app_menu::FIND),
            cmd(Command::FindNext, strings::menus::app_menu::FIND_NEXT),
            cmd(
                Command::FindPrevious,
                strings::menus::app_menu::FIND_PREVIOUS,
            ),
            MenuItem::Separator,
            cmd(Command::ZoomIn, strings::menus::app_menu::ZOOM_IN),
            cmd(Command::ZoomOut, strings::menus::app_menu::ZOOM_OUT),
            cmd(Command::ActualSize, strings::menus::app_menu::ACTUAL_SIZE),
            MenuItem::Separator,
            app(COPY_URL, strings::menus::edit::COPY_URL),
            cmd(Command::SavePage, strings::menus::app_menu::SAVE_PAGE),
            cmd(Command::QrCode, strings::menus::app_menu::QR_CODE),
            cmd(Command::Cast, strings::menus::app_menu::CAST),
            cmd(Command::Print, strings::menus::app_menu::PRINT),
            cmd(
                Command::PrintUsingSystemDialog,
                strings::menus::app_menu::PRINT_USING_SYSTEM_DIALOG,
            ),
        ],
    );

    let history_submenu = MenuItem::submenu(
        strings::menus::app_menu::HISTORY_AND_DATA,
        vec![
            cmd(Command::History, strings::menus::app_menu::HISTORY),
            app(SHOW_DOWNLOADS, strings::menus::window::DOWNLOADS),
            cmd(Command::Extensions, strings::menus::app_menu::EXTENSIONS),
            cmd(
                Command::PasswordManager,
                strings::menus::app_menu::PASSWORD_MANAGER,
            ),
            cmd(Command::TaskManager, strings::menus::app_menu::TASK_MANAGER),
            MenuItem::Separator,
            cmd(
                Command::ClearBrowsingData,
                strings::menus::app_menu::CLEAR_BROWSING_DATA,
            ),
        ],
    );

    let mut developer_items = vec![
        cmd(
            Command::DeveloperTools,
            strings::menus::app_menu::DEVELOPER_TOOLS,
        ),
        cmd(
            Command::JavascriptConsole,
            strings::menus::app_menu::JAVASCRIPT_CONSOLE,
        ),
        cmd(
            Command::InspectElements,
            strings::menus::app_menu::INSPECT_ELEMENTS,
        ),
        cmd(Command::ViewSource, strings::menus::app_menu::VIEW_SOURCE),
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
