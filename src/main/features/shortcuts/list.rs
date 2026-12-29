// Wren Runtime's shortcut list (WrenKeyboard.h), set with each main menu
// (menus/main_menu/), as the spaces' items come and go with the spaces.
// It holds each command's key (rows.rs), Primary+1 to Primary+9 for the
// favourites, and Chrome's keys for the other Chromium commands the menu shows. An item
// shows the key of its action's first entry. A key runs its entry, which
// `App::shortcut` hears (features/commands/), and a click on the item still
// reaches `App::menu_command`.

use wren::{
    ChromiumCommand, MenuItem, Shortcut, ShortcutAction, ShortcutModifiers as Held, ShortcutMoment,
};

use super::Platform;
use super::commands::Action;
use super::keys;
use super::rows::Row;
use crate::db::{Keys, Preference, SpaceId};
use crate::features::commands::{self, FixedCommand};

/// The list, and which of its entries run in a tab's page alone, by their
/// places in it. Those go on, as if they had no entry, for a key anywhere
/// else (`passes_on`).
#[derive(Default)]
pub struct List {
    pub entries: Vec<Shortcut>,
    pub tab_only: Vec<usize>,
}

impl List {
    fn push(&mut self, entry: Shortcut, tab_only: bool) {
        if tab_only {
            self.tab_only.push(self.entries.len());
        }
        self.entries.push(entry);
    }

    // `row`'s action for `keys`, at the moments its preference gives, with
    // `spaces` in the Spaces menu. None for a space that isn't there.
    fn push_row(
        &mut self,
        row: &Row,
        keys: &Keys,
        spaces: &[(SpaceId, String)],
        platform: Platform,
    ) {
        let Some(action) = listed_action(row.command.action, spaces) else {
            return;
        };
        let text_editing = row.command.text_editing;
        let after = if text_editing {
            ShortcutMoment::AfterTextEditing
        } else {
            ShortcutMoment::AfterPage
        };
        // Wren keeps the key from pages as Chrome keeps the keys that open,
        // close and switch its tabs and windows, and has it after the page
        // too, for when a page has it first (`passes_on`). A text field's key
        // stays the field's in Wren's own pages.
        if row.preference == Preference::Wren {
            let before = entry(keys, action.clone(), ShortcutMoment::BeforePage, platform);
            self.push(before, text_editing);
        }
        self.push(entry(keys, action, after, platform), false);
    }

    fn has(&self, key: &str, held: Held, platform: Platform) -> bool {
        let pressed = keys::pressed(key, held, platform);
        self.entries
            .iter()
            .any(|entry| keys::pressed(&entry.key, entry.modifiers, platform) == pressed)
    }
}

/// The list for `rows` on `platform`, with the main menu `menu`, whose Spaces
/// menu lists `spaces`, and `chrome`, Wren Runtime's default list. Of Chrome's
/// keys, only those for the commands the menu shows and for Close Find run, as
/// before Wren Runtime had a list, and none for a command `rows` has or for a
/// key Wren uses.
pub fn build(
    rows: &[Row],
    menu: &[MenuItem],
    spaces: &[(SpaceId, String)],
    chrome: Vec<Shortcut>,
    platform: Platform,
) -> List {
    let mut list = List::default();
    for row in rows {
        if let Some(keys) = &row.keys {
            list.push_row(row, keys, spaces, platform);
        }
    }
    // A second key, while its command has its default one and no other
    // command has taken it.
    for row in rows.iter().filter(|row| row.has_default_keys()) {
        if let Some(also) = &row.command.also
            && !list.has(&also.key, keys::modifiers(also, platform), platform)
        {
            list.push_row(row, also, spaces, platform);
        }
    }
    // Primary+1 to Primary+9, which no item shows: they open the key window's
    // favourites in their order, or select their tabs, in place of Chrome's,
    // which select its tabs.
    for number in 1..=9 {
        let key = Shortcut::new(
            number.to_string(),
            Held::PRIMARY,
            ShortcutAction::App(commands::favorite_item(number)),
        );
        list.push(key, false);
    }
    let mut kept = vec![ChromiumCommand::CloseFind];
    chromium_commands(menu, &mut kept);
    let ours: Vec<ShortcutAction> = rows
        .iter()
        .filter_map(|row| match row.command.action {
            Action::Chromium(command) => Some(ShortcutAction::Chromium(command)),
            Action::Item(_) | Action::Space(_) | Action::TabSwitcher(_) => None,
        })
        .collect();
    for entry in chrome {
        let keep = matches!(entry.action, ShortcutAction::Chromium(command) if kept.contains(&command))
            && !ours.contains(&entry.action)
            && !list.has(&entry.key, entry.modifiers, platform);
        if keep {
            // Escape ends a find in a tab's page alone. Wren's own pages
            // use Escape themselves, as to close the command bar.
            let tab_only = entry.action == ShortcutAction::Chromium(ChromiumCommand::CloseFind);
            list.push(entry, tab_only);
        }
    }
    // On Windows, F11 toggles window full screen (macOS uses MenuRole::ToggleFullScreen).
    if matches!(platform, Platform::Windows) && !list.has("F11", Held::empty(), platform) {
        list.push(
            Shortcut {
                moment: ShortcutMoment::AfterPage,
                ..Shortcut::new(
                    "F11",
                    Held::empty(),
                    ShortcutAction::App(FixedCommand::ToggleFullScreen.id().into()),
                )
            },
            false,
        );
    }
    // On Windows, Alt+F4 closes the window too, whatever key Close Window has.
    // Wren has it before the page, and after it for when a page has it first,
    // as for a command that prefers Wren (`push_row`).
    let close_window = Keys::new("F4").alt();
    if matches!(platform, Platform::Windows)
        && !list.has(
            &close_window.key,
            keys::modifiers(&close_window, platform),
            platform,
        )
    {
        let action = ShortcutAction::App(FixedCommand::CloseWindow.id().into());
        for moment in [ShortcutMoment::BeforePage, ShortcutMoment::AfterPage] {
            list.push(
                entry(&close_window, action.clone(), moment, platform),
                false,
            );
        }
    }
    // Escape closes the active peek, but only once the page and Close Find
    // have left it: Close Find takes it after the page while a find is open,
    // and an entry after the text editing runs after those.
    let close_peek = Shortcut {
        moment: ShortcutMoment::AfterTextEditing,
        ..Shortcut::new(
            "Escape",
            Held::empty(),
            ShortcutAction::App(FixedCommand::ClosePeek.id().into()),
        )
    };
    list.push(close_peek, true);
    list
}

// `action` as the list names it, while `spaces` are in the Spaces menu, or
// none for a space that isn't there.
fn listed_action(action: Action, spaces: &[(SpaceId, String)]) -> Option<ShortcutAction> {
    Some(match action {
        Action::Item(command) => ShortcutAction::App(command.id().into()),
        Action::Chromium(command) => ShortcutAction::Chromium(command),
        Action::TabSwitcher(step) => ShortcutAction::App(step.id().into()),
        Action::Space(place) => ShortcutAction::App(commands::space_item(spaces.get(place - 1)?.0)),
    })
}

// An entry for `keys` that runs `action` at `moment` on `platform`.
fn entry(
    keys: &Keys,
    action: ShortcutAction,
    moment: ShortcutMoment,
    platform: Platform,
) -> Shortcut {
    Shortcut {
        moment,
        ..Shortcut::new(keys.key.clone(), keys::modifiers(keys, platform), action)
    }
}

// Adds the Chromium commands of `items` and their submenus to `commands`.
fn chromium_commands(items: &[MenuItem], commands: &mut Vec<ChromiumCommand>) {
    for item in items {
        match item {
            MenuItem::Submenu { items, .. } => chromium_commands(items, commands),
            MenuItem::Chromium { command, .. } => commands.push(*command),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{ChosenKeys, ShortcutChange, ShortcutChanges};
    use crate::features::shortcuts::rows;

    // Wren Runtime refuses a list with one key on two actions at one moment.
    fn assert_no_key_twice_at_one_moment(list: &List, platform: Platform) {
        for (index, a) in list.entries.iter().enumerate() {
            for b in &list.entries[index + 1..] {
                let same = keys::pressed(&a.key, a.modifiers, platform)
                    == keys::pressed(&b.key, b.modifiers, platform);
                assert!(
                    !(same && a.moment == b.moment && a.action != b.action),
                    "{platform:?}: {a:?} and {b:?}"
                );
            }
        }
    }

    fn spaces() -> Vec<(SpaceId, String)> {
        (1..=10).map(|id| (id, format!("Space {id}"))).collect()
    }

    #[test]
    fn the_default_list_has_no_key_twice() {
        for platform in Platform::ALL {
            let list = build(&rows::defaults(platform), &[], &spaces(), vec![], platform);
            assert_no_key_twice_at_one_moment(&list, platform);
            // Every command, nine spaces' among them, the default `also`
            // keys (Primary+= for Zoom In, those of Widen and Narrow Page on
            // macOS and F12 for Developer Tools on Windows), nine favourites,
            // Escape, and on Windows F11 for full screen and Alt+F4 for Close
            // Window, with the twelve that prefer Wren and Alt+F4 listed twice.
            let extra = match platform {
                Platform::Mac => 3,
                Platform::Windows => 5,
            };
            assert_eq!(list.entries.len(), 53 + 12 + extra + 9 + 1, "{platform:?}");
        }
    }

    #[test]
    fn wren_keeps_the_keys_it_reserves() {
        for platform in Platform::ALL {
            let list = build(&rows::defaults(platform), &[], &spaces(), vec![], platform);
            for entry in list.entries.iter().filter(|entry| match &entry.action {
                ShortcutAction::App(id) => {
                    id.starts_with(commands::FAVORITE_PREFIX)
                        || id == FixedCommand::ToggleFullScreen.id()
                }
                ShortcutAction::Chromium(_) => false,
            }) {
                let keys = Keys {
                    key: entry.key.clone().into(),
                    primary: entry.modifiers.contains(Held::PRIMARY),
                    shift: false,
                    alt: false,
                    control: entry.modifiers.contains(Held::CONTROL),
                };
                assert!(
                    keys::is_reserved(&keys, platform),
                    "{platform:?}: {entry:?}"
                );
            }
        }
    }

    #[test]
    fn alt_f4_closes_the_window_on_windows_alone() {
        for platform in Platform::ALL {
            let list = build(&rows::defaults(platform), &[], &spaces(), vec![], platform);
            let closes: Vec<_> = list
                .entries
                .iter()
                .filter(|entry| entry.key == "F4" && entry.modifiers == Held::ALT)
                .map(|entry| (entry.action.clone(), entry.moment))
                .collect();
            let close = ShortcutAction::App(FixedCommand::CloseWindow.id().into());
            let expected = match platform {
                Platform::Mac => vec![],
                Platform::Windows => vec![
                    (close.clone(), ShortcutMoment::BeforePage),
                    (close, ShortcutMoment::AfterPage),
                ],
            };
            assert_eq!(closes, expected, "{platform:?}");
        }
    }

    #[test]
    fn chromes_keys_yield_to_the_commands() {
        for platform in Platform::ALL {
            let menu = [
                MenuItem::chromium(ChromiumCommand::Reload),
                MenuItem::chromium(ChromiumCommand::Home),
            ];
            let chrome = vec![
                // A command the table has: its key is the table's.
                Shortcut::new(
                    "r",
                    Held::PRIMARY,
                    ShortcutAction::Chromium(ChromiumCommand::Reload),
                ),
                // A key a command has.
                Shortcut::new(
                    "s",
                    Held::PRIMARY,
                    ShortcutAction::Chromium(ChromiumCommand::Home),
                ),
                // A command the menu doesn't show.
                Shortcut::new(
                    "d",
                    Held::PRIMARY,
                    ShortcutAction::Chromium(ChromiumCommand::BookmarkThisTab),
                ),
                Shortcut::new(
                    "h",
                    Held::PRIMARY | Held::SHIFT,
                    ShortcutAction::Chromium(ChromiumCommand::Home),
                ),
            ];
            let list = build(&rows::defaults(platform), &menu, &[], chrome, platform);
            // The commands' entries have their moments, and Chrome's the
            // default one.
            let chromes: Vec<_> = list
                .entries
                .iter()
                .filter(|entry| {
                    matches!(entry.action, ShortcutAction::Chromium(_))
                        && entry.moment == ShortcutMoment::Default
                })
                .collect();
            assert_eq!(chromes.len(), 1, "{platform:?}");
            assert_eq!(chromes[0].key, "h", "{platform:?}");
        }
    }

    #[test]
    fn a_spaces_key_runs_the_space_at_its_place() {
        let spaces = [(7, "Work".to_owned()), (3, "Home".to_owned())];
        for platform in Platform::ALL {
            let space_modifier = match platform {
                Platform::Mac => Held::CONTROL,
                Platform::Windows => Held::ALT,
            };
            let list = build(&rows::defaults(platform), &[], &spaces, vec![], platform);
            let of = |digit: &str, modifier: Held| {
                list.entries
                    .iter()
                    .find(|entry| entry.key == digit && entry.modifiers == modifier)
                    .map(|entry| entry.action.clone())
            };
            assert_eq!(
                of("1", space_modifier),
                Some(ShortcutAction::App(commands::space_item(7))),
                "{platform:?}"
            );
            assert_eq!(
                of("2", space_modifier),
                Some(ShortcutAction::App(commands::space_item(3))),
                "{platform:?}"
            );
            // No third space, so space-3 runs nothing.
            assert_eq!(of("3", space_modifier), None, "{platform:?}");
            // Primary+1..9 stay favourites without colliding with spaces.
            assert_eq!(
                of("1", Held::PRIMARY),
                Some(ShortcutAction::App(commands::favorite_item(1))),
                "{platform:?}"
            );
        }
    }

    #[test]
    fn a_text_fields_key_that_prefers_wren_runs_before_a_tabs_page_alone() {
        for platform in Platform::ALL {
            let mut rows = rows::defaults(platform);
            let back = rows
                .iter_mut()
                .find(|row| row.command.id == "back-alternate")
                .unwrap();
            back.preference = Preference::Wren;
            let list = build(&rows, &[], &[], vec![], platform);
            let before = list
                .entries
                .iter()
                .position(|entry| {
                    entry.key == "ArrowLeft"
                        && entry.action == ShortcutAction::App(FixedCommand::Back.id().into())
                        && entry.moment == ShortcutMoment::BeforePage
                })
                .unwrap();
            assert!(list.tab_only.contains(&before), "{platform:?}");
            assert_no_key_twice_at_one_moment(&list, platform);
        }
    }

    #[test]
    fn windows_developer_tools_includes_f12_fallback() {
        let list = build(
            &rows::defaults(Platform::Windows),
            &[],
            &[],
            vec![],
            Platform::Windows,
        );
        assert!(list.entries.iter().any(|entry| {
            entry.key == "F12"
                && entry.modifiers.is_empty()
                && entry.action == ShortcutAction::Chromium(ChromiumCommand::DeveloperTools)
        }));

        // While Developer Tools keeps its default, another command asking for
        // F12 is refused and Developer Tools keeps F12 without duplicates.
        let mut changes = ShortcutChanges::new();
        changes.insert(
            "reload".into(),
            ShortcutChange {
                keys: Some(ChosenKeys::Keys(Keys::new("F12"))),
                preference: None,
            },
        );
        let rows = rows::resolve(&changes, Platform::Windows);
        let list = build(&rows, &[], &[], vec![], Platform::Windows);
        assert_no_key_twice_at_one_moment(&list, Platform::Windows);
        assert_eq!(
            list.entries
                .iter()
                .filter(|entry| entry.key == "F12" && entry.modifiers.is_empty())
                .count(),
            1
        );

        // Once Developer Tools gives up its default, another command may take F12.
        changes.insert(
            "developer-tools".into(),
            ShortcutChange {
                keys: Some(ChosenKeys::None),
                preference: None,
            },
        );
        let rows = rows::resolve(&changes, Platform::Windows);
        let list = build(&rows, &[], &[], vec![], Platform::Windows);
        assert_no_key_twice_at_one_moment(&list, Platform::Windows);
        assert!(list.entries.iter().any(|entry| {
            entry.key == "F12"
                && entry.modifiers.is_empty()
                && entry.action == ShortcutAction::Chromium(ChromiumCommand::Reload)
        }));
    }
}
