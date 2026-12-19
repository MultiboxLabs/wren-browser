// The commands Settings' Shortcuts pane lists, each with the key Wren gives
// it and who gets that key when a site uses it too. The page lists them by
// the same IDs, under its own names (src/renderer/state/shortcuts.ts). The
// order is the one a command's keys go into Wren Runtime's list in, so of
// two rows for one action, the first is the key its menu item shows.

use wren::ChromiumCommand as Chromium;

use super::Platform;
use super::keys::DIGITS;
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

static MAC_COMMANDS: [Command; 43] = commands_for(Platform::Mac);
static WINDOWS_COMMANDS: [Command; 43] = commands_for(Platform::Windows);

/// Every command, with `platform`'s default keys.
pub fn all(platform: Platform) -> &'static [Command] {
    match platform {
        Platform::Mac => &MAC_COMMANDS,
        Platform::Windows => &WINDOWS_COMMANDS,
    }
}

/// The command `id` names on `platform`, if the table has it.
pub fn command(id: &str, platform: Platform) -> Option<&'static Command> {
    all(platform).iter().find(|command| command.id == id)
}

const fn commands_for(platform: Platform) -> [Command; 43] {
    let mac = matches!(platform, Platform::Mac);
    [
        item(menus::NEW_WINDOW, Keys::new("n").primary(), Wren),
        item(
            menus::NEW_INCOGNITO_WINDOW,
            Keys::new("n").shift().primary(),
            Wren,
        ),
        item(
            menus::NEW_MINI_WREN,
            if mac {
                Keys::new("n").alt().primary()
            } else {
                Keys::new("n").alt().shift()
            },
            Wren,
        )
        .in_every_app(),
        item(menus::NEW_TAB, Keys::new("t").primary(), Wren),
        item(menus::OPEN_COMMAND_BAR, Keys::new("l").primary(), Site),
        item(menus::OPEN_AS_TAB, Keys::new("o").primary(), Site),
        item(menus::CLOSE_TAB, Keys::new("w").primary(), Wren),
        item(menus::CLOSE_WINDOW, Keys::new("w").shift().primary(), Wren),
        item(menus::DUPLICATE_TAB, Keys::new("d").alt().shift(), Site),
        item(
            menus::MOVE_TAB_UP,
            if mac {
                Keys::new("ArrowUp").alt().primary()
            } else {
                Keys::new("ArrowUp").alt().shift()
            },
            Site,
        ),
        item(
            menus::MOVE_TAB_DOWN,
            if mac {
                Keys::new("ArrowDown").alt().primary()
            } else {
                Keys::new("ArrowDown").alt().shift()
            },
            Site,
        ),
        // Wren's Back, not Chromium's, as Chromium's can't return to the
        // tab's opener (tabs/back.rs).
        item(menus::BACK, Keys::new("[").primary(), Site),
        item(
            menus::BACK,
            if mac {
                Keys::new("ArrowLeft").primary()
            } else {
                Keys::new("ArrowLeft").alt()
            },
            Site,
        )
        .named("back-alternate")
        .text_editing(),
        chromium("forward", Chromium::Forward, Keys::new("]").primary(), Site),
        chromium(
            "forward-alternate",
            Chromium::Forward,
            if mac {
                Keys::new("ArrowRight").primary()
            } else {
                Keys::new("ArrowRight").alt()
            },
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
        // Chrome's Primary+S is Toggle Sidebar's.
        chromium(
            "save-page",
            Chromium::SavePage,
            Keys::new("s").shift().primary(),
            Site,
        ),
        item(
            menus::SHOW_DOWNLOADS,
            if mac {
                Keys::new("l").alt().primary()
            } else {
                Keys::new("j").primary()
            },
            Site,
        ),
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
        // Primary++, as Chrome's menu shows it, which a US layout types with ⇧,
        // and Primary+= too, as Chrome zooms in on either.
        chromium_with_also(
            "zoom-in",
            Chromium::ZoomIn,
            Keys::new("+").primary(),
            Site,
            Keys::new("=").primary(),
        ),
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
        chromium(
            "history",
            Chromium::History,
            if mac {
                Keys::new("y").primary()
            } else {
                Keys::new("h").primary()
            },
            Site,
        ),
        chromium(
            "reopen-closed-tab",
            Chromium::ReopenClosedTab,
            Keys::new("t").shift().primary(),
            Wren,
        ),
        chromium("print", Chromium::Print, Keys::new("p").primary(), Site),
        match platform {
            Platform::Mac => chromium(
                "developer-tools",
                Chromium::DeveloperTools,
                Keys::new("i").alt().primary(),
                Site,
            ),
            Platform::Windows => chromium_with_also(
                "developer-tools",
                Chromium::DeveloperTools,
                Keys::new("i").shift().primary(),
                Site,
                Keys::new("F12"),
            ),
        },
        space("space-1", 1, platform),
        space("space-2", 2, platform),
        space("space-3", 3, platform),
        space("space-4", 4, platform),
        space("space-5", 5, platform),
        space("space-6", 6, platform),
        space("space-7", 7, platform),
        space("space-8", 8, platform),
        space("space-9", 9, platform),
    ]
}

impl Command {
    // A command with none of the traits the builders below add.
    const fn new(id: &'static str, action: Action, keys: Keys, prefers: Preference) -> Command {
        Command {
            id,
            action,
            keys,
            prefers,
            text_editing: false,
            in_every_app: false,
            also: None,
        }
    }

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
    Command::new(id, Action::Item(id), keys, prefers)
}

// The command for Chromium's `command`, under `id`.
const fn chromium(id: &'static str, command: Chromium, keys: Keys, prefers: Preference) -> Command {
    Command::new(id, Action::Chromium(command), keys, prefers)
}

// The command for Chromium's `command`, under `id`, with a second key kept
// while it has its default key.
const fn chromium_with_also(
    id: &'static str,
    command: Chromium,
    keys: Keys,
    prefers: Preference,
    also: Keys,
) -> Command {
    Command {
        id,
        action: Action::Chromium(command),
        keys,
        prefers,
        text_editing: false,
        in_every_app: false,
        also: Some(also),
    }
}

// The command for the space at `place`, from 1 to 9, under `id`: ⌃ and
// the place's digit on macOS, Alt and the place's digit on Windows.
const fn space(id: &'static str, place: usize, platform: Platform) -> Command {
    let keys = match platform {
        Platform::Mac => Keys::new(DIGITS[place - 1]).control(),
        Platform::Windows => Keys::new(DIGITS[place - 1]).alt(),
    };
    Command::new(id, Action::Space(place), keys, Site)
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
        for platform in Platform::ALL {
            let commands = all(platform);
            for command in commands {
                let times = listed.iter().filter(|id| **id == command.id).count();
                assert_eq!(times, 1, "{platform:?}: {}", command.id);
            }
            assert_eq!(listed.len(), commands.len(), "{platform:?}");
        }
        let mac_ids: Vec<_> = all(Platform::Mac)
            .iter()
            .map(|command| command.id)
            .collect();
        let windows_ids: Vec<_> = all(Platform::Windows)
            .iter()
            .map(|command| command.id)
            .collect();
        assert_eq!(mac_ids, windows_ids);
    }

    // Ctrl+Alt+<key> collides with AltGr on non-US Windows keyboard layouts,
    // and Windows shortcuts use `primary` rather than `control`.
    #[test]
    fn windows_defaults_avoid_altgr_and_control() {
        for command in all(Platform::Windows) {
            for keys in std::iter::once(&command.keys).chain(command.also.iter()) {
                assert!(
                    !keys.control,
                    "{} uses `control` instead of `primary` on Windows",
                    command.id
                );
                assert!(
                    !(keys.primary && keys.alt),
                    "{} uses Ctrl+Alt (AltGr clash) on Windows: {keys:?}",
                    command.id
                );
            }
        }
    }
}
