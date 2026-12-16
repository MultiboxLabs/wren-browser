// Wren Runtime's shortcut list (WrenKeyboard.h), set with each main menu
// (menus/main_menu.rs), as the spaces' items come and go with the spaces.
// It holds each command's key (rows.rs), ⌘1 to ⌘9 for the favourites,
// and Chrome's keys for the other Chromium commands the menu shows. An item
// shows the key of its action's first entry. A key runs its entry, which
// `App::shortcut` hears (app/commands.rs), and a click on the item still
// reaches `App::menu_command`.

use wren::{
    ChromiumCommand, MenuItem, Shortcut, ShortcutAction, ShortcutModifiers as Held, ShortcutMoment,
};

use super::commands::Action;
use super::keys;
use super::rows::Row;
use crate::db::{Keys, Preference, SpaceId};
use crate::menus::{self, CLOSE_PEEK, FAVORITE};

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
    fn push_row(&mut self, row: &Row, keys: &Keys, spaces: &[(SpaceId, String)]) {
        let Some(action) = listed_action(row.command.action, spaces) else {
            return;
        };
        let text_editing = row.command.text_editing;
        let after = if text_editing {
            ShortcutMoment::AfterTextEditing
        } else {
            ShortcutMoment::AfterPage
        };
        // Wren keeps the key from pages as Chrome keeps the keys that open
        // and close its tabs and windows, and has it after the page too, for
        // when a page has it first (`passes_on`). A text field's key stays
        // the field's in Wren's own pages.
        if row.preference == Preference::Wren {
            let before = entry(keys, action.clone(), ShortcutMoment::BeforePage);
            self.push(before, text_editing);
        }
        self.push(entry(keys, action, after), false);
    }

    fn has(&self, key: &str, held: Held) -> bool {
        let pressed = keys::pressed(key, held);
        self.entries
            .iter()
            .any(|entry| keys::pressed(&entry.key, entry.modifiers) == pressed)
    }
}

/// The list for `rows`, with the main menu `menu`, whose Spaces menu lists
/// `spaces`, and `chrome`, Wren Runtime's default list. Of Chrome's keys,
/// only those for the commands the menu shows and for Close Find run, as
/// before Wren Runtime had a list, and none for a command `rows` has or for
/// a key Wren uses.
pub fn build(
    rows: &[Row],
    menu: &[MenuItem],
    spaces: &[(SpaceId, String)],
    chrome: Vec<Shortcut>,
) -> List {
    let mut list = List::default();
    for row in rows {
        if let Some(keys) = &row.keys {
            list.push_row(row, keys, spaces);
        }
    }
    // A second key, while its command has its default one and no other
    // command has taken it.
    for row in rows.iter().filter(|row| row.has_default_keys()) {
        if let Some(also) = &row.command.also
            && !list.has(&also.key, keys::modifiers(also))
        {
            list.push_row(row, also, spaces);
        }
    }
    // ⌘1 to ⌘9, which no item shows: they open the key window's favourites
    // in their order, or select their tabs, in place of Chrome's, which
    // select its tabs.
    for number in 1..=9 {
        let key = Shortcut::new(
            number.to_string(),
            Held::PRIMARY,
            ShortcutAction::App(format!("{FAVORITE}{number}")),
        );
        list.push(key, false);
    }
    let mut kept = vec![ChromiumCommand::CloseFind];
    chromium_commands(menu, &mut kept);
    let ours: Vec<ShortcutAction> = rows
        .iter()
        .filter_map(|row| match row.command.action {
            Action::Chromium(command) => Some(ShortcutAction::Chromium(command)),
            Action::Item(_) | Action::Space(_) => None,
        })
        .collect();
    for entry in chrome {
        let keep = matches!(entry.action, ShortcutAction::Chromium(command) if kept.contains(&command))
            && !ours.contains(&entry.action)
            && !list.has(&entry.key, entry.modifiers);
        if keep {
            // Escape ends a find in a tab's page alone. Wren's own pages
            // use Escape themselves, as to close the command bar.
            let tab_only = entry.action == ShortcutAction::Chromium(ChromiumCommand::CloseFind);
            list.push(entry, tab_only);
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
            ShortcutAction::App(CLOSE_PEEK.into()),
        )
    };
    list.push(close_peek, true);
    list
}

// `action` as the list names it, while `spaces` are in the Spaces menu, or
// none for a space that isn't there.
fn listed_action(action: Action, spaces: &[(SpaceId, String)]) -> Option<ShortcutAction> {
    Some(match action {
        Action::Item(id) => ShortcutAction::App(id.into()),
        Action::Chromium(command) => ShortcutAction::Chromium(command),
        Action::Space(place) => ShortcutAction::App(menus::space_item(spaces.get(place - 1)?.0)),
    })
}

// An entry for `keys` that runs `action` at `moment`.
fn entry(keys: &Keys, action: ShortcutAction, moment: ShortcutMoment) -> Shortcut {
    Shortcut {
        moment,
        ..Shortcut::new(keys.key.clone(), keys::modifiers(keys), action)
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
    use crate::shortcuts::rows;

    // Wren Runtime refuses a list with one key on two actions at one moment.
    fn assert_no_key_twice_at_one_moment(list: &List) {
        for (index, a) in list.entries.iter().enumerate() {
            for b in &list.entries[index + 1..] {
                let same = keys::pressed(&a.key, a.modifiers) == keys::pressed(&b.key, b.modifiers);
                assert!(
                    !(same && a.moment == b.moment && a.action != b.action),
                    "{a:?} and {b:?}"
                );
            }
        }
    }

    fn spaces() -> Vec<(SpaceId, String)> {
        (1..=10).map(|id| (id, format!("Space {id}"))).collect()
    }

    #[test]
    fn the_default_list_has_no_key_twice() {
        let list = build(&rows::defaults(), &[], &spaces(), vec![]);
        assert_no_key_twice_at_one_moment(&list);
        // Every command, nine spaces' among them, ⌘= for Zoom In, nine
        // favourites and Escape, with the seven that prefer Wren listed
        // twice.
        assert_eq!(list.entries.len(), 43 + 7 + 1 + 9 + 1);
    }

    #[test]
    fn wren_keeps_the_keys_it_reserves() {
        let list = build(&rows::defaults(), &[], &spaces(), vec![]);
        for entry in list.entries.iter().filter(|entry| match &entry.action {
            ShortcutAction::App(id) => id.starts_with(FAVORITE),
            ShortcutAction::Chromium(_) => false,
        }) {
            let keys = Keys {
                key: entry.key.clone().into(),
                primary: entry.modifiers.contains(Held::PRIMARY),
                shift: false,
                alt: false,
                control: entry.modifiers.contains(Held::CONTROL),
            };
            assert!(keys::is_reserved(&keys), "{entry:?}");
        }
    }

    #[test]
    fn chromes_keys_yield_to_the_commands() {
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
        let list = build(&rows::defaults(), &menu, &[], chrome);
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
        assert_eq!(chromes.len(), 1);
        assert_eq!(chromes[0].key, "h");
    }

    #[test]
    fn a_spaces_key_runs_the_space_at_its_place() {
        let spaces = [(7, "Work".to_owned()), (3, "Home".to_owned())];
        let list = build(&rows::defaults(), &[], &spaces, vec![]);
        let of = |digit: &str| {
            list.entries
                .iter()
                .find(|entry| entry.key == digit && entry.modifiers == Held::CONTROL)
                .map(|entry| entry.action.clone())
        };
        assert_eq!(of("1"), Some(ShortcutAction::App(menus::space_item(7))));
        assert_eq!(of("2"), Some(ShortcutAction::App(menus::space_item(3))));
        // No third space, so ⌃3 runs nothing.
        assert_eq!(of("3"), None);
    }

    #[test]
    fn a_text_fields_key_that_prefers_wren_runs_before_a_tabs_page_alone() {
        let mut rows = rows::defaults();
        let back = rows
            .iter_mut()
            .find(|row| row.command.id == "back-alternate")
            .unwrap();
        back.preference = Preference::Wren;
        let list = build(&rows, &[], &[], vec![]);
        let before = list
            .entries
            .iter()
            .position(|entry| {
                entry.key == "ArrowLeft" && entry.moment == ShortcutMoment::BeforePage
            })
            .unwrap();
        assert!(list.tab_only.contains(&before));
        assert_no_key_twice_at_one_moment(&list);
    }
}
