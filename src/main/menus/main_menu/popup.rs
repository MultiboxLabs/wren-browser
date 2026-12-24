// The main menu as a popup, for a platform with no menu bar: Windows shows
// it from the Wren Menu button (ipc/menu.rs). It is the main menu's own
// items, as it has them now, arranged as a popup arranges them, so an item
// added to the main menu shows here, or the test below fails. Chromium's
// commands get labels of Wren's, as Wren Runtime labels them only on macOS,
// and the system's items it keeps become the app's. A command chosen in it
// enters the core as the menu bar's do (`app::commands::menu_command`).

use std::collections::HashMap;
use std::rc::Rc;

use wren::{Browser, ChromiumCommand as Command, MainThread, MenuItem, MenuRole};

use super::{
    BACK, CHECK_FOR_UPDATES, CLOSE_TAB, CLOSE_WINDOW, COPY_URL, DUPLICATE_TAB, IMPORT,
    MOVE_TAB_DOWN, MOVE_TAB_LEFT, MOVE_TAB_RIGHT, MOVE_TAB_TO_ROW_ABOVE, MOVE_TAB_TO_ROW_BELOW,
    MOVE_TAB_UP, NARROW_PAGE, NEW_INCOGNITO_WINDOW, NEW_MINI_WREN, NEW_TAB, NEW_WINDOW,
    OPEN_AS_TAB, OPEN_COMMAND_BAR, OPEN_PEEK_TAB, QUIT, RELOAD_UI, RESET_ONBOARDING,
    SELECT_NEXT_TAB, SELECT_PREVIOUS_TAB, SET_DEFAULT_BROWSER, SHOW_DOWNLOADS, SHOW_SETTINGS,
    SPACE, TOGGLE_ADDRESS_BAR, TOGGLE_FULL_SCREEN, TOGGLE_SIDEBAR, TOGGLE_UI_DEVTOOLS, WIDEN_PAGE,
    front_menu, main_menu,
};
use crate::app::{self, State, strings};
use crate::platform;
use crate::spaces;
use crate::windows::{self, BrowserWindow};

// A place in the popup, for an item of the main menu.
enum Slot {
    // The app's item with this ID.
    App(&'static str),
    // Chromium's command.
    Chromium(Command),
    // The system's item, as the app's item with this ID and label.
    Role(MenuRole, &'static str, &'static str),
    Separator,
    // The Spaces menu, as the main menu has it.
    Spaces,
    Submenu(&'static str, &'static [Slot]),
}

use Slot::{App, Chromium, Role, Separator, Spaces, Submenu};

const POPUP: &[Slot] = &[
    App(NEW_TAB),
    App(OPEN_COMMAND_BAR),
    App(NEW_WINDOW),
    App(NEW_INCOGNITO_WINDOW),
    App(NEW_MINI_WREN),
    Separator,
    App(TOGGLE_SIDEBAR),
    App(TOGGLE_ADDRESS_BAR),
    Role(
        MenuRole::ToggleFullScreen,
        TOGGLE_FULL_SCREEN,
        strings::menus::view::TOGGLE_FULL_SCREEN,
    ),
    Separator,
    Spaces,
    Submenu(strings::menus::tab::TITLE, TAB),
    Submenu(strings::menus::popup::PAGE, PAGE),
    Submenu(strings::menus::popup::HISTORY_AND_DATA, HISTORY_AND_DATA),
    Submenu(strings::menus::popup::DEVELOPER, DEVELOPER),
    Separator,
    App(IMPORT),
    App(SET_DEFAULT_BROWSER),
    App(SHOW_SETTINGS),
    App(CHECK_FOR_UPDATES),
    Separator,
    App(CLOSE_WINDOW),
    // Windows apps say Exit.
    Role(MenuRole::Quit, QUIT, strings::menus::app::EXIT),
];

const TAB: &[Slot] = &[
    App(SELECT_NEXT_TAB),
    App(SELECT_PREVIOUS_TAB),
    Separator,
    App(OPEN_AS_TAB),
    Chromium(Command::NewSplitTab),
    App(DUPLICATE_TAB),
    Chromium(Command::MuteSite),
    Chromium(Command::GroupTab),
    Separator,
    App(MOVE_TAB_UP),
    App(MOVE_TAB_DOWN),
    Separator,
    App(MOVE_TAB_LEFT),
    App(MOVE_TAB_RIGHT),
    App(MOVE_TAB_TO_ROW_ABOVE),
    App(MOVE_TAB_TO_ROW_BELOW),
    Separator,
    App(WIDEN_PAGE),
    App(NARROW_PAGE),
    Separator,
    App(CLOSE_TAB),
    Chromium(Command::ReopenClosedTab),
    Chromium(Command::CloseOtherTabs),
    Chromium(Command::CloseTabsToRight),
];

const PAGE: &[Slot] = &[
    App(BACK),
    Chromium(Command::Forward),
    Chromium(Command::Home),
    Separator,
    Chromium(Command::Reload),
    Chromium(Command::ForceReload),
    Chromium(Command::Stop),
    Separator,
    Chromium(Command::Find),
    Chromium(Command::FindNext),
    Chromium(Command::FindPrevious),
    Separator,
    Chromium(Command::ZoomIn),
    Chromium(Command::ZoomOut),
    Chromium(Command::ActualSize),
    Separator,
    App(COPY_URL),
    Chromium(Command::SavePage),
    Chromium(Command::QrCode),
    Chromium(Command::Cast),
    Chromium(Command::Print),
    Chromium(Command::PrintUsingSystemDialog),
];

const HISTORY_AND_DATA: &[Slot] = &[
    Chromium(Command::History),
    App(SHOW_DOWNLOADS),
    Chromium(Command::Extensions),
    Chromium(Command::PasswordManager),
    Chromium(Command::TaskManager),
    Separator,
    Chromium(Command::ClearBrowsingData),
];

// The development menu's items are in a development build's main menu alone.
const DEVELOPER: &[Slot] = &[
    Chromium(Command::DeveloperTools),
    Chromium(Command::JavascriptConsole),
    Chromium(Command::InspectElements),
    Chromium(Command::ViewSource),
    Separator,
    App(TOGGLE_UI_DEVTOOLS),
    App(RELOAD_UI),
    App(OPEN_PEEK_TAB),
    App(RESET_ONBOARDING),
];

/// Shows the main menu's popup at `point` in `window`'s page, and runs the
/// command chosen, as the menu bar would. `closed` runs as the menu closes,
/// before the command.
pub fn show_popup(
    state: &Rc<State>,
    mt: MainThread,
    window: &BrowserWindow,
    point: (f64, f64),
    closed: impl FnOnce() + 'static,
) -> Result<(), String> {
    let browser = window.browser();
    let items = popup(state, browser.as_ref());
    let style = crate::menus::style(state, windows::menu_look(window));
    let owner = window.page.web_view.view();
    let state = state.clone();
    let chosen_browser = browser.clone();
    platform::show_context_menu(mt, owner, point, &items, browser, style, move |chosen| {
        closed();
        if let Some(id) = chosen {
            app::commands::menu_command(&state, mt, &id, chosen_browser);
        }
    })
}

// The main menu as it is now, arranged as the popup. A Chromium command is
// greyed out where `browser` would not run it.
fn popup(state: &State, browser: Option<&Browser>) -> Vec<MenuItem> {
    let front = front_menu(state);
    let menu = main_menu(
        &spaces::ordered(state),
        front,
        state.updates.available(),
        state.default_browser.get(),
        None,
    );
    let runs = |command| {
        !front.blocked
            && browser.is_some_and(|browser| browser.is_chromium_command_enabled(command))
    };
    lay_out(POPUP, &mut Found::of(menu), &runs)
}

// The main menu's items, by what they are.
#[derive(Default)]
struct Found {
    items: HashMap<String, MenuItem>,
    commands: HashMap<Command, MenuItem>,
    roles: Vec<MenuRole>,
    spaces: Vec<MenuItem>,
}

impl Found {
    fn of(menu: Vec<MenuItem>) -> Found {
        let mut found = Found::default();
        found.read(menu);
        found
    }

    fn read(&mut self, items: Vec<MenuItem>) {
        for item in items {
            match item {
                MenuItem::Submenu { items, .. } => self.read(items),
                MenuItem::Item { ref id, .. } if id.starts_with(SPACE) => self.spaces.push(item),
                MenuItem::Item { ref id, .. } => {
                    self.items.insert(id.clone(), item);
                }
                MenuItem::Chromium { command, .. } => {
                    self.commands.insert(command, item);
                }
                MenuItem::Role { role, .. } => self.roles.push(role),
                MenuItem::Separator | MenuItem::Page { .. } => {}
            }
        }
    }
}

// The items `slots` place, taken from `found`. A slot for an item the main
// menu lacks now, such as the development menu's outside a development
// build, is left out.
fn lay_out(slots: &[Slot], found: &mut Found, runs: &dyn Fn(Command) -> bool) -> Vec<MenuItem> {
    let mut items = Vec::with_capacity(slots.len());
    for slot in slots {
        let item = match slot {
            App(id) => found.items.remove(*id),
            Chromium(command) => match found.commands.remove(command) {
                Some(MenuItem::Chromium { label, enabled, .. }) => Some(MenuItem::Chromium {
                    command: *command,
                    label: label.or_else(|| label_of(*command).map(Into::into)),
                    enabled: enabled && runs(*command),
                }),
                _ => None,
            },
            Role(role, id, label) => found
                .roles
                .contains(role)
                .then(|| MenuItem::item(*id, *label)),
            Separator => Some(MenuItem::Separator),
            Spaces => (!found.spaces.is_empty()).then(|| {
                MenuItem::submenu(
                    strings::menus::spaces::TITLE,
                    std::mem::take(&mut found.spaces),
                )
            }),
            Submenu(label, slots) => Some(MenuItem::submenu(*label, lay_out(slots, found, runs))),
        };
        items.extend(item);
    }
    items
}

// The label of Chromium's command. Wren Runtime fills one in only in a menu it
// draws, and on Windows the popup is Wren's.
// TODO(Wren Runtime): ask Wren Runtime for each command's label, once it can
// (0.9.0), and keep only those it has no text for. A label the main menu sets,
// such as Close Tabs Below, still comes first.
fn label_of(command: Command) -> Option<&'static str> {
    Some(match command {
        Command::NewSplitTab => strings::menus::chromium::NEW_SPLIT_TAB,
        Command::ReopenClosedTab => strings::menus::chromium::REOPEN_CLOSED_TAB,
        Command::SavePage => strings::menus::chromium::SAVE_PAGE,
        Command::QrCode => strings::menus::chromium::QR_CODE,
        Command::Print => strings::menus::chromium::PRINT,
        Command::PrintUsingSystemDialog => strings::menus::chromium::PRINT_USING_SYSTEM_DIALOG,
        Command::Find => strings::menus::chromium::FIND,
        Command::FindNext => strings::menus::chromium::FIND_NEXT,
        Command::FindPrevious => strings::menus::chromium::FIND_PREVIOUS,
        Command::Reload => strings::menus::chromium::RELOAD,
        Command::ForceReload => strings::menus::chromium::FORCE_RELOAD,
        Command::Stop => strings::menus::chromium::STOP,
        Command::ActualSize => strings::menus::chromium::ACTUAL_SIZE,
        Command::ZoomIn => strings::menus::chromium::ZOOM_IN,
        Command::ZoomOut => strings::menus::chromium::ZOOM_OUT,
        Command::Cast => strings::menus::chromium::CAST,
        Command::DeveloperTools => strings::menus::chromium::DEVELOPER_TOOLS,
        Command::JavascriptConsole => strings::menus::chromium::JAVASCRIPT_CONSOLE,
        Command::InspectElements => strings::menus::chromium::INSPECT_ELEMENTS,
        Command::ViewSource => strings::menus::chromium::VIEW_SOURCE,
        Command::Forward => strings::menus::chromium::FORWARD,
        Command::Home => strings::menus::chromium::HOME,
        Command::History => strings::menus::chromium::HISTORY,
        Command::ClearBrowsingData => strings::menus::chromium::CLEAR_BROWSING_DATA,
        Command::MuteSite => strings::menus::chromium::MUTE_SITE,
        Command::GroupTab => strings::menus::chromium::GROUP_TAB,
        Command::CloseOtherTabs => strings::menus::chromium::CLOSE_OTHER_TABS,
        Command::Extensions => strings::menus::chromium::EXTENSIONS,
        Command::PasswordManager => strings::menus::chromium::PASSWORD_MANAGER,
        Command::TaskManager => strings::menus::chromium::TASK_MANAGER,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use wren::QuitWarningState;

    use super::super::TOGGLE_QUIT_WARNING;
    use super::super::front::tests::base_front;
    use super::*;

    // The main menu's items the popup leaves out, each with why.
    const LEFT_OUT: &[(&str, &str)] = &[(
        TOGGLE_QUIT_WARNING,
        "Wren Runtime's Warn Before Quitting prompt is macOS's alone",
    )];

    // The whole main menu of a development build, Warn Before Quitting too.
    fn whole_main_menu() -> Found {
        let warning = Some(QuitWarningState {
            on: false,
            managed: false,
        });
        Found::of(main_menu(&[], base_front(), true, None, warning))
    }

    fn placed(slots: &[Slot], apps: &mut Vec<&'static str>, commands: &mut Vec<Command>) {
        for slot in slots {
            match slot {
                App(id) | Role(_, id, _) => apps.push(id),
                Chromium(command) => commands.push(*command),
                Submenu(_, slots) => placed(slots, apps, commands),
                Separator | Spaces => {}
            }
        }
    }

    #[test]
    fn places_or_leaves_out_every_item_of_the_main_menu() {
        let (mut apps, mut commands) = (Vec::new(), Vec::new());
        placed(POPUP, &mut apps, &mut commands);
        let found = whole_main_menu();
        for id in found.items.keys() {
            let left_out = LEFT_OUT.iter().any(|(left, _)| left == id);
            assert!(
                apps.contains(&id.as_str()) || left_out,
                "the main menu's {id} is neither in the popup nor in LEFT_OUT"
            );
        }
        for command in found.commands.keys() {
            assert!(
                commands.contains(command),
                "the main menu's {command:?} is not in the popup"
            );
        }
    }

    #[test]
    fn places_only_what_the_main_menu_has() {
        let mut found = whole_main_menu();
        let menu = lay_out(POPUP, &mut found, &|_| true);
        let (mut apps, mut commands) = (Vec::new(), Vec::new());
        placed(POPUP, &mut apps, &mut commands);
        let (mut shown_apps, mut shown_commands) = (Vec::new(), Vec::new());
        shown(&menu, &mut shown_apps, &mut shown_commands);
        assert_eq!(
            shown_apps.len(),
            apps.len(),
            "a slot names an item the main menu lacks"
        );
        assert_eq!(
            shown_commands.len(),
            commands.len(),
            "a slot names a command the main menu lacks"
        );
    }

    #[test]
    fn labels_every_command_and_calls_quit_exit() {
        let menu = lay_out(POPUP, &mut whole_main_menu(), &|_| true);
        for item in all(&menu) {
            if let MenuItem::Chromium { command, label, .. } = item {
                assert!(label.is_some(), "{command:?} has no label");
            }
        }
        assert!(all(&menu).iter().any(|item| matches!(
            item,
            MenuItem::Item { id, label, .. } if id == QUIT && label == strings::menus::app::EXIT
        )));
    }

    fn shown(items: &[MenuItem], apps: &mut Vec<String>, commands: &mut Vec<Command>) {
        for item in all(items) {
            match item {
                MenuItem::Item { id, .. } => apps.push(id.clone()),
                MenuItem::Chromium { command, .. } => commands.push(*command),
                _ => {}
            }
        }
    }

    fn all(items: &[MenuItem]) -> Vec<&MenuItem> {
        items
            .iter()
            .flat_map(|item| match item {
                MenuItem::Submenu { items, .. } => all(items),
                _ => vec![item],
            })
            .collect()
    }
}
