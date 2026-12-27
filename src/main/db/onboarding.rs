// Onboarding persistence: whether the user has finished onboarding, what
// they chose for their first space until it is made, and whether the
// database holds any record of a prior run. Decisions on applying the first
// space choice live in `features/onboarding.rs` and `features/profiles/`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::settings::set;
use super::spaces::checked_icon;
use super::theme::SpaceTheme;
use super::{Db, Source};

const ONBOARDED: &str = "onboarded";
const FIRST_SPACE: &str = "firstSpace";

/// The icon and theme onboarding chose for the first space; it keeps its own
/// of what was not chosen.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, TS)]
pub struct FirstSpace {
    pub icon: Option<String>,
    pub theme: Option<SpaceTheme>,
}

impl FirstSpace {
    /// Validates the chosen icon and theme, or explains why either is invalid.
    pub fn checked(self) -> Result<FirstSpace, String> {
        Ok(FirstSpace {
            icon: self.icon.as_deref().map(checked_icon).transpose()?,
            theme: self.theme.map(SpaceTheme::checked).transpose()?,
        })
    }
}

impl Db {
    /// Whether the user has finished onboarding. An error counts as done, so
    /// a database that can't be read never keeps them from the app.
    pub fn onboarded(&self) -> bool {
        self.setting(ONBOARDED).unwrap_or_else(|error| {
            eprintln!("Wren could not read whether onboarding is done: {error}");
            Some(true)
        }) == Some(true)
    }

    /// Notes that the user has finished onboarding, or, for Reset
    /// Onboarding, that they have not.
    pub fn set_onboarded(&self, onboarded: bool) -> Result<(), String> {
        match onboarded {
            true => set(&self.conn, ONBOARDED, &true),
            false => self.forget(ONBOARDED),
        }
    }

    /// Whether the database has no record of a prior run: not an in-memory
    /// fallback, not in the place of a damaged one, no `lastVersion` recorded
    /// yet, and no stored profiles, spaces or saved windows. Call before
    /// `note_version` writes `lastVersion`.
    pub fn is_first_run(&self) -> bool {
        if self.fell_back() || matches!(self.source, Source::Made { replaces: true }) {
            return false;
        }
        let prior_version = self
            .setting::<String>("lastVersion")
            .unwrap_or_else(|error| {
                eprintln!("Wren could not read the last version: {error}");
                Some(String::new())
            })
            .is_some();
        if prior_version {
            return false;
        }
        let has_profiles = self.has_profiles().unwrap_or(true);
        let has_spaces = self.has_spaces().unwrap_or(true);
        let has_windows = self
            .saved_windows()
            .map_or(true, |windows| !windows.is_empty());
        !has_profiles && !has_spaces && !has_windows
    }

    /// Reads the stored first-space choice without removing it.
    pub fn get_first_space(&self) -> Result<Option<FirstSpace>, String> {
        self.setting(FIRST_SPACE)
    }

    /// Stores the first-space choice after validating its icon and theme.
    pub fn set_first_space(&self, chosen: FirstSpace) -> Result<(), String> {
        let chosen = chosen.checked()?;
        set(&self.conn, FIRST_SPACE, &chosen)
    }

    /// Clears any stored first-space choice.
    pub fn clear_first_space(&self) -> Result<(), String> {
        self.forget(FIRST_SPACE)
    }

    /// Returns and clears the stored first-space choice, or defaults if none
    /// was stored.
    pub fn take_first_space(&self) -> FirstSpace {
        let chosen = self.get_first_space().ok().flatten();
        if chosen.is_some()
            && let Err(error) = self.clear_first_space()
        {
            eprintln!("Wren could not forget what was chosen for the first space: {error}");
        }
        chosen.unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::FirstSpace;
    use crate::db::test_db as db;
    use crate::db::theme::SpaceTheme;
    use crate::db::{DEFAULT_ICON, NewSpace};

    #[test]
    fn is_not_done_until_it_is_set_and_again_once_reset() {
        let db = db();
        assert!(!db.onboarded());
        db.set_onboarded(true).unwrap();
        assert!(db.onboarded());
        db.set_onboarded(false).unwrap();
        assert!(!db.onboarded());
    }

    #[test]
    fn first_space_round_trips_and_take_clears_it() {
        let db = db();
        assert_eq!(db.get_first_space().unwrap(), None);
        let chosen = FirstSpace {
            icon: Some("lucide:leaf".into()),
            theme: Some(SpaceTheme::default_for("#0a84ff")),
        };
        db.set_first_space(chosen.clone()).unwrap();
        assert_eq!(db.get_first_space().unwrap(), Some(chosen.clone()));
        assert_eq!(db.take_first_space(), chosen);
        assert_eq!(db.get_first_space().unwrap(), None);
        assert_eq!(db.take_first_space(), FirstSpace::default());
    }

    #[test]
    fn set_first_space_rejects_invalid_icon() {
        let db = db();
        let bad = FirstSpace {
            icon: Some("not-an-icon".into()),
            theme: None,
        };
        assert!(db.set_first_space(bad).is_err());
        assert_eq!(db.get_first_space().unwrap(), None);
    }

    #[test]
    fn is_first_run_detects_prior_version_profiles_spaces_and_windows() {
        let fresh = db();
        assert!(fresh.is_first_run());

        let with_version = db();
        with_version.note_version("1.0.0").unwrap();
        assert!(!with_version.is_first_run());

        let with_profile = db();
        with_profile.add_profile("Default").unwrap();
        assert!(!with_profile.is_first_run());

        let with_space = db();
        with_space
            .create_space(
                "Default",
                NewSpace {
                    name: "Personal".into(),
                    icon: DEFAULT_ICON.into(),
                    theme: SpaceTheme::default_for("#0a84ff"),
                },
            )
            .unwrap();
        assert!(!with_space.is_first_run());

        let with_window = db();
        with_window.add_window().unwrap();
        assert!(!with_window.is_first_run());
    }
}
