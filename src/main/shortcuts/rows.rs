// Each command as it is now: its default (commands.rs) with what the user
// changed of it (db/shortcuts.rs). A change that no longer holds, as a
// newer version gave its key to another command by default, or it was kept
// before a key was reserved, falls back to the command's default, or to no
// key if that has gone too. No two commands ever have one key.

use super::commands::{COMMANDS, Command};
use super::keys;
use crate::db::{ChosenKeys, Keys, Preference, ShortcutChange, ShortcutChanges};

/// A command as it is now.
#[derive(Clone, Debug)]
pub struct Row {
    pub command: &'static Command,
    /// Its key, or none.
    pub keys: Option<Keys>,
    /// Who gets its key when a site uses it too.
    pub preference: Preference,
}

impl Row {
    /// Whether it has its default key.
    pub fn has_default_keys(&self) -> bool {
        self.keys
            .as_ref()
            .is_some_and(|keys| keys::same(keys, &self.command.keys))
    }

    /// Whether its key or its preference differs from its default.
    pub fn is_changed(&self) -> bool {
        !self.has_default_keys() || self.preference != self.command.prefers
    }
}

/// Every command, in the table's order, with `changes`. The commands whose
/// keys are unchanged have theirs first. Then each changed one, in order,
/// has the key chosen if it may and it is free, and last, each whose key
/// was not, its default if that is free.
pub fn resolve(changes: &ShortcutChanges) -> Vec<Row> {
    let change = |command: &Command| -> Option<&ShortcutChange> { changes.get(command.id) };
    let chosen = |command: &Command| change(command).and_then(|change| change.keys.clone());
    let mut rows: Vec<Row> = COMMANDS
        .iter()
        .map(|command| Row {
            command,
            keys: chosen(command).is_none().then(|| command.keys.clone()),
            preference: change(command)
                .and_then(|change| change.preference)
                .filter(|_| !command.in_every_app)
                .unwrap_or(command.prefers),
        })
        .collect();
    let mut refused = Vec::new();
    for (index, command) in COMMANDS.iter().enumerate() {
        if let Some(ChosenKeys::Keys(keys)) = chosen(command) {
            if is_free(&rows, &keys) {
                rows[index].keys = Some(keys);
            } else {
                refused.push(index);
            }
        }
    }
    for index in refused {
        let keys = &COMMANDS[index].keys;
        if is_free(&rows, keys) {
            rows[index].keys = Some(keys.clone());
        }
    }
    rows
}

/// The row in `rows` whose command has `keys`, if one does.
pub fn holder<'a>(rows: &'a [Row], keys: &Keys) -> Option<&'a Row> {
    rows.iter()
        .find(|row| row.keys.as_ref().is_some_and(|its| keys::same(its, keys)))
}

// Whether a command may have `keys` while the others have what `rows`
// gives them.
fn is_free(rows: &[Row], keys: &Keys) -> bool {
    keys::is_shortcut(keys) && !keys::is_reserved(keys) && holder(rows, keys).is_none()
}

/// Every command with its default key and preference.
pub fn defaults() -> Vec<Row> {
    resolve(&ShortcutChanges::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row<'a>(rows: &'a [Row], id: &str) -> &'a Row {
        rows.iter().find(|row| row.command.id == id).unwrap()
    }

    fn change(keys: ChosenKeys) -> ShortcutChange {
        ShortcutChange {
            keys: Some(keys),
            preference: None,
        }
    }

    #[test]
    fn no_default_key_is_another_commands_or_reserved() {
        let rows = defaults();
        for (index, row) in rows.iter().enumerate() {
            let keys = row.keys.as_ref().unwrap();
            assert!(
                keys::is_shortcut(keys),
                "{} can't be listed",
                row.command.id
            );
            assert!(!keys::is_reserved(keys), "{} is reserved", row.command.id);
            assert!(row.has_default_keys() && !row.is_changed());
            for other in &rows[index + 1..] {
                assert!(
                    !keys::same(keys, other.keys.as_ref().unwrap()),
                    "{} and {} have one key",
                    row.command.id,
                    other.command.id
                );
            }
        }
    }

    #[test]
    fn a_changed_key_is_kept_if_free() {
        let mut changes = ShortcutChanges::new();
        changes.insert(
            "find".into(),
            change(ChosenKeys::Keys(Keys::new("k").primary())),
        );
        changes.insert("print".into(), change(ChosenKeys::None));
        let rows = resolve(&changes);
        assert!(keys::same(
            row(&rows, "find").keys.as_ref().unwrap(),
            &Keys::new("k").primary()
        ));
        assert!(row(&rows, "find").is_changed());
        assert_eq!(row(&rows, "print").keys, None);
    }

    #[test]
    fn a_key_given_away_can_be_taken_by_another() {
        let mut changes = ShortcutChanges::new();
        changes.insert(
            "find".into(),
            change(ChosenKeys::Keys(Keys::new("k").primary())),
        );
        changes.insert(
            "print".into(),
            change(ChosenKeys::Keys(Keys::new("f").primary())),
        );
        let rows = resolve(&changes);
        assert!(keys::same(
            row(&rows, "print").keys.as_ref().unwrap(),
            &Keys::new("f").primary()
        ));
    }

    #[test]
    fn a_change_that_no_longer_holds_falls_back() {
        let mut changes = ShortcutChanges::new();
        // ⌘L is Open Command Bar's by default, and ⌘Q is reserved.
        changes.insert(
            "find".into(),
            change(ChosenKeys::Keys(Keys::new("l").primary())),
        );
        changes.insert(
            "print".into(),
            change(ChosenKeys::Keys(Keys::new("q").primary())),
        );
        let rows = resolve(&changes);
        assert!(row(&rows, "find").has_default_keys());
        assert!(row(&rows, "print").has_default_keys());
        // Its default taken too, it has none.
        changes.insert(
            "history".into(),
            change(ChosenKeys::Keys(Keys::new("f").primary())),
        );
        let rows = resolve(&changes);
        assert_eq!(row(&rows, "find").keys, None);
    }

    #[test]
    fn a_key_in_every_app_has_no_preference() {
        let mut changes = ShortcutChanges::new();
        changes.insert(
            "new-mini-wren".into(),
            ShortcutChange {
                keys: None,
                preference: Some(Preference::Site),
            },
        );
        assert_eq!(
            row(&resolve(&changes), "new-mini-wren").preference,
            Preference::Wren
        );
    }
}
