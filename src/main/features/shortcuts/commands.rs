// The commands Settings' Shortcuts pane lists, each with the key Wren gives
// it and who gets that key when a site uses it too. The page lists them by
// the same IDs, under its own names (src/renderer/state/shortcuts.ts). The
// order is the one a command's keys go into Wren Runtime's list in, so of
// two rows for one action, the first is the key its menu item shows.

use serde::Serialize;
use ts_rs::TS;
use wren::ChromiumCommand as Chromium;

use super::Platform;
use super::keys::DIGITS;
use crate::db::Keys;
use crate::db::Preference::{self, Site, Wren};
use crate::features::commands::FixedCommand;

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
    /// A step of the tab switcher, which `App::shortcut` hands to
    /// tab_switcher.rs. No menu item shows it.
    TabSwitcher(SwitcherStep),
}

/// Which way a key moves the tab switcher's selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwitcherStep {
    Forward,
    Back,
}

impl SwitcherStep {
    /// The ID of its command, which its entries in the list have too.
    pub const fn id(self) -> &'static str {
        match self {
            SwitcherStep::Forward => "tab-switcher-forward",
            SwitcherStep::Back => "tab-switcher-back",
        }
    }

    /// The step whose command `id` names, if it is one's.
    pub fn of(id: &str) -> Option<SwitcherStep> {
        [SwitcherStep::Forward, SwitcherStep::Back]
            .into_iter()
            .find(|step| step.id() == id)
    }
}

/// Why Wren always gets a command's key, so that it has no preference to
/// choose.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Fixed {
    /// Its key works in every app, as Wren takes it from the system, so no
    /// site ever gets it first (windows/mini_wren/from_apps.rs).
    InEveryApp,
    /// What it opens lasts while its key's modifiers are held, and a key a
    /// site had first could come once they were let go
    /// (tab_switcher.rs).
    WhileHeld,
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
    /// keys that open, close and switch windows and tabs, as Chrome keeps
    /// those from pages, and for Toggle Sidebar's; the site for the rest.
    pub prefers: Preference,
    /// A text field uses its key too, as ⌘← moves the caret: preferring the
    /// site, it runs after text editing, and preferring Wren, it runs
    /// before the page in a tab's page alone (list.rs).
    pub text_editing: bool,
    /// Why it has no preference to choose, if it has none.
    pub fixed: Option<Fixed>,
    /// A second key it keeps, which no item shows, while it has its default
    /// key.
    pub also: Option<Keys>,
}

static MAC_COMMANDS: [Command; 53] = commands_for(Platform::Mac);
static WINDOWS_COMMANDS: [Command; 53] = commands_for(Platform::Windows);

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

const fn commands_for(platform: Platform) -> [Command; 53] {
    let mac = matches!(platform, Platform::Mac);
    [
        item(FixedCommand::NewWindow.id(), Keys::new("n").primary(), Wren),
        item(
            FixedCommand::NewIncognitoWindow.id(),
            Keys::new("n").shift().primary(),
            Wren,
        ),
        item(
            FixedCommand::NewMiniWren.id(),
            if mac {
                Keys::new("n").alt().primary()
            } else {
                Keys::new("n").alt().shift()
            },
            Wren,
        )
        .fixed(Fixed::InEveryApp),
        item(FixedCommand::NewTab.id(), Keys::new("t").primary(), Wren),
        item(
            FixedCommand::OpenCommandBar.id(),
            Keys::new("l").primary(),
            Site,
        ),
        item(FixedCommand::OpenAsTab.id(), Keys::new("o").primary(), Site),
        item(FixedCommand::CloseTab.id(), Keys::new("w").primary(), Wren),
        item(
            FixedCommand::CloseWindow.id(),
            Keys::new("w").shift().primary(),
            Wren,
        ),
        item(
            FixedCommand::DuplicateTab.id(),
            Keys::new("d").alt().shift(),
            Site,
        ),
        item(
            FixedCommand::MoveTabUp.id(),
            if mac {
                Keys::new("ArrowUp").alt().primary()
            } else {
                Keys::new("ArrowUp").alt().shift()
            },
            Site,
        ),
        item(
            FixedCommand::MoveTabDown.id(),
            if mac {
                Keys::new("ArrowDown").alt().primary()
            } else {
                Keys::new("ArrowDown").alt().shift()
            },
            Site,
        ),
        tab_switcher(
            SwitcherStep::Forward,
            if mac {
                Keys::new("Tab").control()
            } else {
                Keys::new("Tab").primary()
            },
        ),
        tab_switcher(
            SwitcherStep::Back,
            if mac {
                Keys::new("Tab").shift().control()
            } else {
                Keys::new("Tab").shift().primary()
            },
        ),
        item(
            FixedCommand::SelectNextTab.id(),
            if mac {
                Keys::new("ArrowRight").alt().primary()
            } else {
                Keys::new("PageDown").primary()
            },
            Wren,
        ),
        item(
            FixedCommand::SelectPreviousTab.id(),
            if mac {
                Keys::new("ArrowLeft").alt().primary()
            } else {
                Keys::new("PageUp").primary()
            },
            Wren,
        ),
        // Among a stack's rows. On Windows, along the row as Chrome moves a tab.
        item(
            FixedCommand::MoveTabLeft.id(),
            if mac {
                Keys::new("ArrowLeft").alt().shift().primary()
            } else {
                Keys::new("PageUp").shift().primary()
            },
            Site,
        ),
        item(
            FixedCommand::MoveTabRight.id(),
            if mac {
                Keys::new("ArrowRight").alt().shift().primary()
            } else {
                Keys::new("PageDown").shift().primary()
            },
            Site,
        ),
        item(
            FixedCommand::MoveTabToRowAbove.id(),
            if mac {
                Keys::new("ArrowUp").alt().shift().primary()
            } else {
                Keys::new("PageUp").alt().shift()
            },
            Site,
        ),
        item(
            FixedCommand::MoveTabToRowBelow.id(),
            if mac {
                Keys::new("ArrowDown").alt().shift().primary()
            } else {
                Keys::new("PageDown").alt().shift()
            },
            Site,
        ),
        // On macOS each with ⇧ and without, whatever the layout types them with:
        // ⌘⌥+ is ⇧ and = on a US one, and ⌘⌥_ is ⇧ and -.
        match platform {
            Platform::Mac => with_also(
                FixedCommand::WidenPage.id(),
                Action::Item(FixedCommand::WidenPage.id()),
                Keys::new("+").alt().primary(),
                Site,
                Keys::new("=").alt().primary(),
            ),
            Platform::Windows => item(
                FixedCommand::WidenPage.id(),
                Keys::new("=").alt().shift(),
                Site,
            ),
        },
        match platform {
            Platform::Mac => with_also(
                FixedCommand::NarrowPage.id(),
                Action::Item(FixedCommand::NarrowPage.id()),
                Keys::new("-").alt().primary(),
                Site,
                Keys::new("_").alt().primary(),
            ),
            Platform::Windows => item(
                FixedCommand::NarrowPage.id(),
                Keys::new("-").alt().shift(),
                Site,
            ),
        },
        // Wren's Back, not Chromium's, as Chromium's can't return to the
        // tab's opener (tabs/back.rs).
        item(FixedCommand::Back.id(), Keys::new("[").primary(), Site),
        item(
            FixedCommand::Back.id(),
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
        item(
            FixedCommand::CopyUrl.id(),
            Keys::new("c").shift().primary(),
            Site,
        ),
        item(
            FixedCommand::ToggleSidebar.id(),
            Keys::new("s").primary(),
            Wren,
        ),
        item(
            FixedCommand::ToggleAddressBar.id(),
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
            FixedCommand::ShowDownloads.id(),
            if mac {
                Keys::new("l").alt().primary()
            } else {
                Keys::new("j").primary()
            },
            Site,
        ),
        item(
            FixedCommand::ShowSettings.id(),
            Keys::new(",").primary(),
            Site,
        ),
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
        with_also(
            "zoom-in",
            Action::Chromium(Chromium::ZoomIn),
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
            Platform::Windows => with_also(
                "developer-tools",
                Action::Chromium(Chromium::DeveloperTools),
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
            fixed: None,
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

    const fn fixed(mut self, why: Fixed) -> Command {
        self.fixed = Some(why);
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

// The command for `action`, under `id`, with a second key kept while it has its
// default key.
const fn with_also(
    id: &'static str,
    action: Action,
    keys: Keys,
    prefers: Preference,
    also: Keys,
) -> Command {
    Command {
        id,
        action,
        keys,
        prefers,
        text_editing: false,
        fixed: None,
        also: Some(also),
    }
}

// The command for the tab switcher's `step`.
const fn tab_switcher(step: SwitcherStep, keys: Keys) -> Command {
    Command::new(step.id(), Action::TabSwitcher(step), keys, Wren).fixed(Fixed::WhileHeld)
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
        let pane = include_str!("../../../renderer/state/shortcuts.ts");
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
