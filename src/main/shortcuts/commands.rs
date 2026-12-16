// The commands Settings' Shortcuts pane lists, each with the key Wren gives
// it and who gets that key when a site uses it too. The page lists them by
// the same IDs, under its own names (src/renderer/state/shortcuts.ts). The
// order is the one a command's keys go into Wren Runtime's list in, so of
// two rows for one action, the first is the key its menu item shows.

use wren::ChromiumCommand as Chromium;

use crate::db::Keys;
use crate::db::Preference::{self, Site, Wren};
use crate::menus;

/// What a command's key runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// One of Wren's main menu items, by its ID, which `App::shortcut`
    /// hears (app/commands.rs).
    Item(&'static str),
    /// One of Chromium's commands, which Wren Runtime runs.
    Chromium(Chromium),
    /// The space at this place, from 1, of the Spaces menu, whose item for
    /// it shows the key. Nothing while there are fewer spaces.
    Space(usize),
}

/// A command of the pane's: a key for one action.
#[derive(Debug)]
pub struct Command {
    /// The pane's and the database's name for it. A main menu item's
    /// command has the item's ID.
    pub id: &'static str,
    pub action: Action,
    /// Its default key.
    pub keys: Keys,
    /// Who gets its key by default when a site uses it too. Wren for the
    /// keys that open and close windows and tabs, as Chrome keeps those
    /// from pages, and the site for the rest.
    pub prefers: Preference,
    /// A text field uses its key too, as ⌘← moves the caret: preferring the
    /// site, it runs after text editing, and preferring Wren, it runs
    /// before the page in a tab's page alone (list.rs).
    pub text_editing: bool,
    /// Its key works in every app, as Wren takes it from the system, so no
    /// site ever gets it first and it has no preference to choose
    /// (windows/mini_wren/from_apps.rs).
    pub in_every_app: bool,
    /// A second key it keeps, which no item shows, while it has its default
    /// key.
    pub also: Option<Keys>,
}

/// Every command.
pub static COMMANDS: &[Command] = &[
    item(menus::NEW_WINDOW, Keys::new("n").primary(), Wren),
    item(
        menus::NEW_INCOGNITO_WINDOW,
        Keys::new("n").shift().primary(),
        Wren,
    ),
    item(menus::NEW_MINI_WREN, Keys::new("n").alt().primary(), Wren).in_every_app(),
    item(menus::NEW_TAB, Keys::new("t").primary(), Wren),
    item(menus::OPEN_COMMAND_BAR, Keys::new("l").primary(), Site),
    item(menus::OPEN_AS_TAB, Keys::new("o").primary(), Site),
    item(menus::CLOSE_TAB, Keys::new("w").primary(), Wren),
    item(menus::CLOSE_WINDOW, Keys::new("w").shift().primary(), Wren),
    item(menus::DUPLICATE_TAB, Keys::new("d").alt().shift(), Site),
    item(
        menus::MOVE_TAB_UP,
        Keys::new("ArrowUp").alt().primary(),
        Site,
    ),
    item(
        menus::MOVE_TAB_DOWN,
        Keys::new("ArrowDown").alt().primary(),
        Site,
    ),
    // Wren's Back, not Chromium's, as Chromium's can't return to the
    // tab's opener (tabs/back.rs).
    item(menus::BACK, Keys::new("[").primary(), Site),
    item(menus::BACK, Keys::new("ArrowLeft").primary(), Site)
        .named("back-alternate")
        .text_editing(),
    chromium("forward", Chromium::Forward, Keys::new("]").primary(), Site),
    chromium(
        "forward-alternate",
        Chromium::Forward,
        Keys::new("ArrowRight").primary(),
        Site,
    )
    .text_editing(),
    chromium("reload", Chromium::Reload, Keys::new("r").primary(), Site),
    chromium(
        "force-reload",
        Chromium::ForceReload,
        Keys::new("r").shift().primary(),
        Site,
    ),
    chromium("stop", Chromium::Stop, Keys::new(".").primary(), Site),
    item(menus::COPY_URL, Keys::new("c").shift().primary(), Site),
    item(menus::TOGGLE_SIDEBAR, Keys::new("s").primary(), Site),
    item(
        menus::TOGGLE_ADDRESS_BAR,
        Keys::new("d").shift().primary(),
        Site,
    ),
    // Chrome's ⌘S is Toggle Sidebar's.
    chromium(
        "save-page",
        Chromium::SavePage,
        Keys::new("s").shift().primary(),
        Site,
    ),
    item(menus::SHOW_DOWNLOADS, Keys::new("l").alt().primary(), Site),
    item(menus::SHOW_SETTINGS, Keys::new(",").primary(), Site),
    chromium("find", Chromium::Find, Keys::new("f").primary(), Site),
    chromium(
        "find-next",
        Chromium::FindNext,
        Keys::new("g").primary(),
        Site,
    ),
    chromium(
        "find-previous",
        Chromium::FindPrevious,
        Keys::new("g").shift().primary(),
        Site,
    ),
    // ⌘+, as Chrome's menu shows it, which a US layout types with ⇧, and
    // ⌘= too, as Chrome zooms in on either.
    Command {
        id: "zoom-in",
        action: Action::Chromium(Chromium::ZoomIn),
        keys: Keys::new("+").primary(),
        prefers: Site,
        text_editing: false,
        in_every_app: false,
        also: Some(Keys::new("=").primary()),
    },
    chromium(
        "zoom-out",
        Chromium::ZoomOut,
        Keys::new("-").primary(),
        Site,
    ),
    chromium(
        "reset-zoom",
        Chromium::ActualSize,
        Keys::new("0").primary(),
        Site,
    ),
    chromium("history", Chromium::History, Keys::new("y").primary(), Site),
    chromium(
        "reopen-closed-tab",
        Chromium::ReopenClosedTab,
        Keys::new("t").shift().primary(),
        Wren,
    ),
    chromium("print", Chromium::Print, Keys::new("p").primary(), Site),
    chromium(
        "developer-tools",
        Chromium::DeveloperTools,
        Keys::new("i").alt().primary(),
        Site,
    ),
    space("space-1", 1),
    space("space-2", 2),
    space("space-3", 3),
    space("space-4", 4),
    space("space-5", 5),
    space("space-6", 6),
    space("space-7", 7),
    space("space-8", 8),
    space("space-9", 9),
];

/// The command `id` names, if the table has it.
pub fn command(id: &str) -> Option<&'static Command> {
    COMMANDS.iter().find(|command| command.id == id)
}

impl Command {
    // The command under `id` in place of its own.
    const fn named(mut self, id: &'static str) -> Command {
        self.id = id;
        self
    }

    const fn text_editing(mut self) -> Command {
        self.text_editing = true;
        self
    }

    const fn in_every_app(mut self) -> Command {
        self.in_every_app = true;
        self
    }
}

// The command for Wren's main menu item `id`, under the item's ID.
const fn item(id: &'static str, keys: Keys, prefers: Preference) -> Command {
    Command {
        id,
        action: Action::Item(id),
        keys,
        prefers,
        text_editing: false,
        in_every_app: false,
        also: None,
    }
}

// The command for Chromium's `command`, under `id`.
const fn chromium(id: &'static str, command: Chromium, keys: Keys, prefers: Preference) -> Command {
    Command {
        id,
        action: Action::Chromium(command),
        keys,
        prefers,
        text_editing: false,
        in_every_app: false,
        also: None,
    }
}

// The command for the space at `place`, from 1 to 9, under `id`: ⌃ and
// the place's digit.
const fn space(id: &'static str, place: usize) -> Command {
    const DIGITS: [&str; 9] = ["1", "2", "3", "4", "5", "6", "7", "8", "9"];
    Command {
        id,
        action: Action::Space(place),
        keys: Keys::new(DIGITS[place - 1]).control(),
        prefers: Site,
        text_editing: false,
        in_every_app: false,
        also: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // The pane lists the commands by these IDs under names of its own, so a
    // command it leaves out has a key nobody can see or change there.
    #[test]
    fn the_pane_lists_every_command_once() {
        let pane = include_str!("../../renderer/state/shortcuts.ts");
        // Each command of the pane's is written `{ id: "…", name: … }`.
        let listed: Vec<&str> = pane
            .split("{ id: \"")
            .skip(1)
            .filter_map(|rest| rest.split_once("\", name: "))
            .map(|(id, _)| id)
            .collect();
        for command in COMMANDS {
            let times = listed.iter().filter(|id| **id == command.id).count();
            assert_eq!(times, 1, "{}", command.id);
        }
        assert_eq!(listed.len(), COMMANDS.len());
    }
}
