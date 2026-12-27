// Each command as it is now: its default (commands.rs) with what the user
// changed of it (db/shortcuts.rs). A change that no longer holds, as a
// newer version gave its key to another command by default, or it was kept
// before a key was reserved, falls back to the command's default, or to no
// key if that has gone too. No two commands ever have one key.

use super::Platform;
use super::commands::{self, Command};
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
    platform: Platform,
}

impl Row {
    /// Whether it has its default key.
    pub fn has_default_keys(&self) -> bool {
        self.keys
            .as_ref()
            .is_some_and(|keys| keys::same(keys, &self.command.keys, self.platform))
    }

    /// Whether its key or its preference differs from its default.
    pub fn is_changed(&self) -> bool {
        !self.has_default_keys() || self.preference != self.command.prefers
    }
}

/// Every command on `platform`, in the table's order, with `changes`. The
/// commands whose keys are unchanged have theirs first. Then each changed
/// one, in order, has the key chosen if it may and it is free, and last,
/// each whose key was not, its default if that is free.
pub fn resolve(changes: &ShortcutChanges, platform: Platform) -> Vec<Row> {
    let commands = commands::all(platform);
    let change = |command: &Command| -> Option<&ShortcutChange> { changes.get(command.id) };
    let chosen = |command: &Command| change(command).and_then(|change| change.keys.clone());
    let mut rows: Vec<Row> = commands
        .iter()
        .map(|command| Row {
            command,
            keys: chosen(command).is_none().then(|| command.keys.clone()),
            preference: change(command)
                .and_then(|change| change.preference)
                .filter(|_| command.fixed.is_none())
                .unwrap_or(command.prefers),
            platform,
        })
        .collect();
    let mut refused = Vec::new();
    for (index, command) in commands.iter().enumerate() {
        if let Some(ChosenKeys::Keys(keys)) = chosen(command) {
            let keys = keys::normalize(&keys, platform);
            if is_free(&rows, &keys, platform) {
                rows[index].keys = Some(keys);
            } else {
                refused.push(index);
            }
        }
    }
    for index in refused {
        let keys = &commands[index].keys;
        if is_free(&rows, keys, platform) {
            rows[index].keys = Some(keys.clone());
        }
    }
    rows
}

/// The row in `rows` whose command holds `keys` on `platform`, if one does,
/// including an active `also` fallback key while its command keeps its default.
pub fn holder<'a>(rows: &'a [Row], keys: &Keys, platform: Platform) -> Option<&'a Row> {
    rows.iter()
        .find(|row| {
            row.keys
                .as_ref()
                .is_some_and(|its| keys::same(its, keys, platform))
        })
        .or_else(|| {
            rows.iter().find(|row| {
                row.has_default_keys()
                    && row
                        .command
                        .also
                        .as_ref()
                        .is_some_and(|also| keys::same(also, keys, platform))
            })
        })
}

// Whether a command may have `keys` on `platform` while the others have what
// `rows` gives them.
fn is_free(rows: &[Row], keys: &Keys, platform: Platform) -> bool {
    keys::is_shortcut(keys)
        && !keys::is_reserved(keys, platform)
        && holder(rows, keys, platform).is_none()
}

/// Every command on `platform` with its default key and preference.
pub fn defaults(platform: Platform) -> Vec<Row> {
    resolve(&ShortcutChanges::new(), platform)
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
        for platform in Platform::ALL {
            let rows = defaults(platform);
            for (index, row) in rows.iter().enumerate() {
                let keys = row.keys.as_ref().unwrap();
                assert!(
                    keys::is_shortcut(keys),
                    "{platform:?}: {} can't be listed",
                    row.command.id
                );
                assert!(
                    !keys::is_reserved(keys, platform),
                    "{platform:?}: {} is reserved",
                    row.command.id
                );
                assert!(
                    row.has_default_keys() && !row.is_changed(),
                    "{platform:?}: {}",
                    row.command.id
                );
                if let Some(also) = &row.command.also {
                    assert!(
                        keys::is_shortcut(also),
                        "{platform:?}: {}'s also key can't be listed",
                        row.command.id
                    );
                    assert!(
                        !keys::is_reserved(also, platform),
                        "{platform:?}: {}'s also key is reserved",
                        row.command.id
                    );
                    assert!(
                        !keys::same(keys, also, platform),
                        "{platform:?}: {} duplicates its own also key",
                        row.command.id
                    );
                }
                for other in &rows[index + 1..] {
                    let other_keys = other.keys.as_ref().unwrap();
                    assert!(
                        !keys::same(keys, other_keys, platform),
                        "{platform:?}: {} and {} have one key",
                        row.command.id,
                        other.command.id
                    );
                    if let Some(also) = &row.command.also {
                        assert!(
                            !keys::same(also, other_keys, platform),
                            "{platform:?}: {}'s also key and {} have one key",
                            row.command.id,
                            other.command.id
                        );
                    }
                    if let Some(other_also) = &other.command.also {
                        assert!(
                            !keys::same(keys, other_also, platform),
                            "{platform:?}: {} and {}'s also key have one key",
                            row.command.id,
                            other.command.id
                        );
                    }
                    if let (Some(also), Some(other_also)) = (&row.command.also, &other.command.also)
                    {
                        assert!(
                            !keys::same(also, other_also, platform),
                            "{platform:?}: {}'s also key and {}'s also key have one key",
                            row.command.id,
                            other.command.id
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_changed_key_is_kept_if_free() {
        for platform in Platform::ALL {
            let mut changes = ShortcutChanges::new();
            changes.insert(
                "find".into(),
                change(ChosenKeys::Keys(Keys::new("k").primary())),
            );
            changes.insert("print".into(), change(ChosenKeys::None));
            let rows = resolve(&changes, platform);
            assert!(keys::same(
                row(&rows, "find").keys.as_ref().unwrap(),
                &Keys::new("k").primary(),
                platform,
            ));
            assert!(row(&rows, "find").is_changed());
            assert_eq!(row(&rows, "print").keys, None);
        }
    }

    #[test]
    fn a_key_given_away_can_be_taken_by_another() {
        for platform in Platform::ALL {
            let mut changes = ShortcutChanges::new();
            changes.insert(
                "find".into(),
                change(ChosenKeys::Keys(Keys::new("k").primary())),
            );
            changes.insert(
                "print".into(),
                change(ChosenKeys::Keys(Keys::new("f").primary())),
            );
            let rows = resolve(&changes, platform);
            assert!(keys::same(
                row(&rows, "print").keys.as_ref().unwrap(),
                &Keys::new("f").primary(),
                platform,
            ));
        }
    }

    #[test]
    fn a_change_that_no_longer_holds_falls_back() {
        for platform in Platform::ALL {
            let reserved = match platform {
                Platform::Mac => Keys::new("q").primary(),
                Platform::Windows => Keys::new("y").primary(),
            };
            let mut changes = ShortcutChanges::new();
            // Primary+L is Open Command Bar's by default, and `reserved` is reserved.
            changes.insert(
                "find".into(),
                change(ChosenKeys::Keys(Keys::new("l").primary())),
            );
            changes.insert("print".into(), change(ChosenKeys::Keys(reserved)));
            let rows = resolve(&changes, platform);
            assert!(row(&rows, "find").has_default_keys());
            assert!(row(&rows, "print").has_default_keys());
            // Its default taken too, it has none.
            changes.insert(
                "history".into(),
                change(ChosenKeys::Keys(Keys::new("f").primary())),
            );
            let rows = resolve(&changes, platform);
            assert_eq!(row(&rows, "find").keys, None);
        }
    }

    #[test]
    fn a_key_wren_always_gets_has_no_preference() {
        use super::super::commands::SwitcherStep;
        use crate::features::commands::FixedCommand;

        for platform in Platform::ALL {
            let mut changes = ShortcutChanges::new();
            for id in [FixedCommand::NewMiniWren.id(), SwitcherStep::Forward.id()] {
                changes.insert(
                    id.into(),
                    ShortcutChange {
                        keys: None,
                        preference: Some(Preference::Site),
                    },
                );
                assert_eq!(
                    row(&resolve(&changes, platform), id).preference,
                    Preference::Wren,
                    "{platform:?}: {id}"
                );
            }
        }
    }

    #[test]
    fn holder_reports_active_also_fallback_keys_only_while_at_default() {
        for platform in Platform::ALL {
            let defaults = defaults(platform);
            assert_eq!(
                holder(&defaults, &Keys::new("=").primary(), platform).map(|r| r.command.id),
                Some("zoom-in"),
                "{platform:?}"
            );

            // Rebinding Zoom In releases its `also` fallback key (`Primary+=`).
            let mut changes = ShortcutChanges::new();
            changes.insert("zoom-in".into(), change(ChosenKeys::None));
            let rows = resolve(&changes, platform);
            assert_eq!(
                holder(&rows, &Keys::new("=").primary(), platform).map(|r| r.command.id),
                None,
                "{platform:?}"
            );
        }

        // Windows F12 fallback for Developer Tools.
        let win_defaults = defaults(Platform::Windows);
        assert_eq!(
            holder(&win_defaults, &Keys::new("F12"), Platform::Windows).map(|r| r.command.id),
            Some("developer-tools")
        );
        let mut win_changes = ShortcutChanges::new();
        win_changes.insert("developer-tools".into(), change(ChosenKeys::None));
        let win_rows = resolve(&win_changes, Platform::Windows);
        assert_eq!(
            holder(&win_rows, &Keys::new("F12"), Platform::Windows).map(|r| r.command.id),
            None
        );

        // macOS Cmd+Opt+= and Cmd+Opt+_ fallbacks for Widen / Narrow Page.
        let mac_defaults = defaults(Platform::Mac);
        assert_eq!(
            holder(
                &mac_defaults,
                &Keys::new("=").alt().primary(),
                Platform::Mac
            )
            .map(|r| r.command.id),
            Some("widen-page")
        );
        assert_eq!(
            holder(
                &mac_defaults,
                &Keys::new("_").alt().primary(),
                Platform::Mac
            )
            .map(|r| r.command.id),
            Some("narrow-page")
        );
    }

    #[test]
    fn windows_normalizes_control_changes_and_holders() {
        let mut changes = ShortcutChanges::new();
        changes.insert(
            "find".into(),
            change(ChosenKeys::Keys(Keys::new("k").control())),
        );
        // Ctrl+1 is reserved on Windows even when stored with `control: true`.
        changes.insert(
            "print".into(),
            change(ChosenKeys::Keys(Keys::new("1").control())),
        );
        let rows = resolve(&changes, Platform::Windows);
        assert_eq!(row(&rows, "find").keys, Some(Keys::new("k").primary()));
        assert_eq!(
            holder(&rows, &Keys::new("k").control(), Platform::Windows).map(|r| r.command.id),
            Some("find")
        );
        assert!(row(&rows, "print").has_default_keys());
    }
}
