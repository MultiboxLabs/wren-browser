// The main menu as a popup, for a platform with no menu bar: Windows shows
// it from the Wren Menu button (ipc/menu.rs). It is the main menu's own
// items, as it has them now, arranged as a popup arranges them, so an item
// added to the main menu shows here, or the test below fails. Chromium's
// commands get Chrome's labels, as Wren Runtime adds them only to a menu it
// draws, and the system's items it keeps become the app's. A command chosen
// in it runs through `commands::menu_command` as the menu bar's do.

use std::collections::HashMap;

use wren::{Browser, ChromiumCommand as Command, MainThread, MenuItem, MenuRole};

use super::main_menu;
use crate::app::{State, strings};
use crate::features::commands::{self, AppCommand, FixedCommand};
use crate::features::settings;
use crate::features::spaces;

// A place in the popup, for an item of the main menu.
enum Slot {
    // The app's item with this command.
    App(FixedCommand),
    // Chromium's command.
    Chromium(Command),
    // The system's item, as the app's item with this command and label.
    Role(MenuRole, FixedCommand, &'static str),
    Separator,
    // The Spaces menu, as the main menu has it.
    Spaces,
    Submenu(&'static str, &'static [Slot]),
}

use Slot::{App, Chromium, Role, Separator, Spaces, Submenu};

const POPUP: &[Slot] = &[
    App(FixedCommand::NewTab),
    App(FixedCommand::OpenCommandBar),
    App(FixedCommand::NewWindow),
    App(FixedCommand::NewIncognitoWindow),
    App(FixedCommand::NewMiniWren),
    Separator,
    App(FixedCommand::ToggleSidebar),
    App(FixedCommand::ToggleAddressBar),
    Role(
        MenuRole::ToggleFullScreen,
        FixedCommand::ToggleFullScreen,
        strings::menus::view::TOGGLE_FULL_SCREEN,
    ),
    Separator,
    Spaces,
    Submenu(strings::menus::tab::TITLE, TAB),
    Submenu(strings::menus::popup::PAGE, PAGE),
    Submenu(strings::menus::popup::HISTORY_AND_DATA, HISTORY_AND_DATA),
    Submenu(strings::menus::popup::DEVELOPER, DEVELOPER),
    Separator,
    App(FixedCommand::Import),
    App(FixedCommand::SetDefaultBrowser),
    App(FixedCommand::ShowSettings),
    App(FixedCommand::CheckForUpdates),
    Separator,
    App(FixedCommand::CloseWindow),
    // Windows apps say Exit.
    Role(
        MenuRole::Quit,
        FixedCommand::Quit,
        strings::menus::app::EXIT,
    ),
];

const TAB: &[Slot] = &[
    App(FixedCommand::SelectNextTab),
    App(FixedCommand::SelectPreviousTab),
    Separator,
    App(FixedCommand::OpenAsTab),
    Chromium(Command::NewSplitTab),
    App(FixedCommand::DuplicateTab),
    Chromium(Command::MuteSite),
    Chromium(Command::GroupTab),
    Separator,
    App(FixedCommand::MoveTabUp),
    App(FixedCommand::MoveTabDown),
    Separator,
    App(FixedCommand::MoveTabLeft),
    App(FixedCommand::MoveTabRight),
    App(FixedCommand::MoveTabToRowAbove),
    App(FixedCommand::MoveTabToRowBelow),
    Separator,
    App(FixedCommand::WidenPage),
    App(FixedCommand::NarrowPage),
    Separator,
    App(FixedCommand::CloseTab),
    Chromium(Command::ReopenClosedTab),
    Chromium(Command::CloseOtherTabs),
    Chromium(Command::CloseTabsToRight),
];

const PAGE: &[Slot] = &[
    App(FixedCommand::Back),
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
    App(FixedCommand::CopyUrl),
    Chromium(Command::SavePage),
    Chromium(Command::QrCode),
    Chromium(Command::Cast),
    Chromium(Command::Print),
    Chromium(Command::PrintUsingSystemDialog),
];

const HISTORY_AND_DATA: &[Slot] = &[
    Chromium(Command::History),
    App(FixedCommand::ShowDownloads),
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
    App(FixedCommand::ToggleUiDevtools),
    App(FixedCommand::ReloadUi),
    App(FixedCommand::OpenPeekTab),
    App(FixedCommand::ResetOnboarding),
];

/// The main menu as it is now, arranged as a popup for platforms with no
/// menu bar (`ipc/menu.rs`). A Chromium command is greyed out where `browser`
/// would not run it.
pub fn popup_items(state: &State, mt: MainThread, browser: Option<&Browser>) -> Vec<MenuItem> {
    let front = commands::front::compute(state);
    let menu = main_menu(
        &spaces::ordered(state),
        front,
        state.updates.available(),
        settings::default_browser(state),
        None,
    );
    let runs = |command| {
        !front.blocked
            && browser.is_some_and(|browser| browser.is_chromium_command_enabled(command))
    };
    let label = |command| label_of(command, |command| mt.chromium_command_label(command));
    lay_out(POPUP, &mut Found::of(menu), &runs, &label)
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
                MenuItem::Item { ref id, .. }
                    if matches!(AppCommand::from_id(id), Some(AppCommand::Space(_))) =>
                {
                    self.spaces.push(item)
                }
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
// build, is left out; leading, consecutive and trailing separators and empty
// submenus are omitted too. A command `runs` refuses is greyed out, and one
// without a label of the main menu's takes `label_for`'s.
fn lay_out(
    slots: &[Slot],
    found: &mut Found,
    runs: &dyn Fn(Command) -> bool,
    label_for: &dyn Fn(Command) -> Option<String>,
) -> Vec<MenuItem> {
    let mut items = Vec::with_capacity(slots.len());
    let mut pending_separator = false;
    for slot in slots {
        if matches!(slot, Separator) {
            pending_separator = !items.is_empty();
            continue;
        }
        let item = match slot {
            App(command) => found.items.remove(command.id()),
            Chromium(command) => match found.commands.remove(command) {
                Some(MenuItem::Chromium { label, enabled, .. }) => Some(MenuItem::Chromium {
                    command: *command,
                    label: label.or_else(|| label_for(*command)),
                    enabled: enabled && runs(*command),
                }),
                _ => None,
            },
            Role(role, command, label) => found
                .roles
                .contains(role)
                .then(|| MenuItem::item(command.id(), *label)),
            Separator => unreachable!(),
            Spaces => (!found.spaces.is_empty()).then(|| {
                MenuItem::submenu(
                    strings::menus::spaces::TITLE,
                    std::mem::take(&mut found.spaces),
                )
            }),
            Submenu(label, slots) => {
                let sub = lay_out(slots, found, runs, label_for);
                (!sub.is_empty()).then(|| MenuItem::submenu(*label, sub))
            }
        };
        if let Some(item) = item {
            if pending_separator {
                items.push(MenuItem::Separator);
                pending_separator = false;
            }
            items.push(item);
        }
    }
    items
}

// The label of Chromium's command, for one the main menu gives none: Chrome's,
// as Wren Runtime fills one in only in a menu it draws, and on Windows the
// popup is Wren's. `chrome` answers "" for a command Chrome has none for.
fn label_of(command: Command, chrome: impl FnOnce(Command) -> String) -> Option<String> {
    let label = chrome(command);
    if label.is_empty() {
        own_label(command).map(Into::into)
    } else {
        Some(label)
    }
}

// Wren's label for a command Chrome has none for on Windows.
fn own_label(command: Command) -> Option<&'static str> {
    match command {
        Command::FindNext => Some(strings::menus::chromium::FIND_NEXT),
        Command::FindPrevious => Some(strings::menus::chromium::FIND_PREVIOUS),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use wren::QuitWarningState;

    use super::*;
    use crate::features::commands::front::tests::base_front;

    // The main menu's items the popup leaves out, each with why.
    const LEFT_OUT: &[(&str, &str)] = &[(
        FixedCommand::ToggleQuitWarning.id(),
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
                App(command) | Role(_, command, _) => apps.push(command.id()),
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
        let menu = lay_out(POPUP, &mut found, &|_| true, &|_| None);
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

    // What Chrome has no label for on Windows, as WrenCommands.h lists it.
    fn chrome_label(command: Command) -> String {
        let has_none = matches!(
            command,
            Command::SelectTab1
                | Command::SelectTab2
                | Command::SelectTab3
                | Command::SelectTab4
                | Command::SelectTab5
                | Command::SelectTab6
                | Command::SelectTab7
                | Command::SelectTab8
                | Command::SelectLastTab
                | Command::MoveTabNext
                | Command::MoveTabPrevious
                | Command::PagePasswords
                | Command::SelectNextTab
                | Command::SelectPreviousTab
                | Command::FindNext
                | Command::FindPrevious
        );
        if has_none {
            String::new()
        } else {
            "Chrome's".into()
        }
    }

    #[test]
    fn labels_every_command_and_calls_quit_exit() {
        let label = |command| label_of(command, chrome_label);
        let menu = lay_out(POPUP, &mut whole_main_menu(), &|_| true, &label);
        for item in all(&menu) {
            if let MenuItem::Chromium { command, label, .. } = item {
                assert!(label.is_some(), "{command:?} has no label");
            }
        }
        assert!(all(&menu).iter().any(|item| matches!(
            item,
            MenuItem::Item { id, label, .. } if id == FixedCommand::Quit.id() && label == strings::menus::app::EXIT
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

    fn assert_clean_separators(items: &[MenuItem]) {
        assert!(
            !matches!(items.first(), Some(MenuItem::Separator)),
            "leading separator in menu"
        );
        assert!(
            !matches!(items.last(), Some(MenuItem::Separator)),
            "trailing separator in menu"
        );
        for pair in items.windows(2) {
            assert!(
                !matches!(pair, [MenuItem::Separator, MenuItem::Separator]),
                "consecutive separators in menu"
            );
        }
        for item in items {
            if let MenuItem::Submenu { items, .. } = item {
                assert!(!items.is_empty(), "empty submenu emitted");
                assert_clean_separators(items);
            }
        }
    }

    #[test]
    fn release_popup_strips_trailing_and_empty_separators() {
        let mut found = whole_main_menu();
        // Simulate a release build where debug-only development items are absent.
        for debug_item in [
            FixedCommand::ToggleUiDevtools,
            FixedCommand::ReloadUi,
            FixedCommand::OpenPeekTab,
            FixedCommand::ResetOnboarding,
        ] {
            found.items.remove(debug_item.id());
        }
        let menu = lay_out(POPUP, &mut found, &|_| true, &|_| None);
        assert_clean_separators(&menu);

        // Developer submenu ends with ViewSource and has no trailing separator.
        let developer = menu
            .iter()
            .find_map(|item| match item {
                MenuItem::Submenu { label, items, .. }
                    if label.as_deref() == Some(strings::menus::popup::DEVELOPER) =>
                {
                    Some(items)
                }
                _ => None,
            })
            .expect("developer submenu present");
        assert!(matches!(
            developer.last(),
            Some(MenuItem::Chromium {
                command: Command::ViewSource,
                ..
            })
        ));
    }

    #[test]
    fn lay_out_drops_leading_consecutive_trailing_separators_and_empty_submenus() {
        const SLOTS: &[Slot] = &[
            Separator,
            App(FixedCommand::NewTab),
            Separator,
            Submenu("Empty", &[App(FixedCommand::ResetOnboarding)]),
            Separator,
            App(FixedCommand::CloseWindow),
            Separator,
        ];
        let mut found = Found::default();
        found.items.insert(
            FixedCommand::NewTab.id().into(),
            MenuItem::item(FixedCommand::NewTab.id(), "New Tab"),
        );
        found.items.insert(
            FixedCommand::CloseWindow.id().into(),
            MenuItem::item(FixedCommand::CloseWindow.id(), "Close Window"),
        );
        let menu = lay_out(SLOTS, &mut found, &|_| true, &|_| None);
        assert_clean_separators(&menu);
        assert_eq!(menu.len(), 3);
        assert!(
            matches!(menu[0], MenuItem::Item { ref id, .. } if id == FixedCommand::NewTab.id())
        );
        assert!(matches!(menu[1], MenuItem::Separator));
        assert!(
            matches!(menu[2], MenuItem::Item { ref id, .. } if id == FixedCommand::CloseWindow.id())
        );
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
