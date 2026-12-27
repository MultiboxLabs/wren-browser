// SQL primitives for the `profiles` table, which mirrors Chromium's profile
// IDs so spaces, pins and saved windows cascade when a profile is forgotten.
// Profile syncing, avatars and default-space policy live in
// `features/profiles/`.

use super::{Db, ensure_profile, sql};

impl Db {
    /// Adds a profile the database has not met, with no space. Whether it
    /// added it.
    pub fn add_profile(&self, id: &str) -> Result<bool, String> {
        ensure_profile(&self.conn, id)
    }

    /// Whether the database has any profile rows.
    pub fn has_profiles(&self) -> Result<bool, String> {
        self.conn
            .query_row("SELECT EXISTS (SELECT 1 FROM profiles)", [], |row| {
                row.get(0)
            })
            .map_err(sql)
    }

    /// Whether the profile has nothing of the user's: no pins, in its spaces
    /// or its favourites. A space Wren gave it may be there, empty.
    pub fn profile_is_empty(&self, id: &str) -> Result<bool, String> {
        self.conn
            .query_row(
                "SELECT NOT EXISTS (SELECT 1 FROM pins WHERE profile_id = ?1)",
                [id],
                |row| row.get(0),
            )
            .map_err(sql)
    }

    /// Deletes the profile, and with it its spaces, pins and saved windows.
    pub fn forget_profile(&self, id: &str) -> Result<(), String> {
        self.conn
            .execute("DELETE FROM profiles WHERE id = ?1", [id])
            .map(drop)
            .map_err(sql)
    }
}

#[cfg(test)]
mod tests {
    use crate::db::{DEFAULT_ICON, NewPin, NewSpace, PinPage, PinPlace, SpaceTheme, test_db as db};

    fn sample_space(name: &str) -> NewSpace {
        NewSpace {
            name: name.into(),
            icon: DEFAULT_ICON.into(),
            theme: SpaceTheme::default_for("#0a84ff"),
        }
    }

    #[test]
    fn add_profile_inserts_once_and_has_profiles_tracks_rows() {
        let db = db();
        assert!(!db.has_profiles().unwrap());
        assert!(db.add_profile("a").unwrap());
        assert!(!db.add_profile("a").unwrap());
        assert!(db.has_profiles().unwrap());
        db.forget_profile("a").unwrap();
        assert!(!db.has_profiles().unwrap());
    }

    #[test]
    fn spaces_go_with_their_profile() {
        let db = db();
        db.create_space("a", sample_space("Alpha")).unwrap();
        assert!(!db.list_spaces().unwrap().is_empty());
        db.forget_profile("a").unwrap();
        assert!(db.list_spaces().unwrap().is_empty());
    }

    #[test]
    fn a_profile_with_only_an_empty_space_is_empty() {
        let db = db();
        db.create_space("a", sample_space("Alpha")).unwrap();
        assert!(db.profile_is_empty("a").unwrap());
    }

    #[test]
    fn icons_are_checked() {
        let db = db();
        let with = |icon: &str| NewSpace {
            name: "S".into(),
            icon: icon.into(),
            theme: SpaceTheme::default_for("#ffffff"),
        };
        assert!(db.create_space("a", with("lucide:orbit")).is_ok());
        assert!(db.create_space("a", with("lucide:Orbit")).is_err());
        assert!(db.create_space("a", with("orbit")).is_err());
        assert!(db.create_space("a", with("")).is_err());
    }

    #[test]
    fn profile_is_empty_detects_favourites_and_space_pins() {
        let db = db();
        let space = db.create_space("a", sample_space("Alpha")).unwrap().id;
        db.add_profile("b").unwrap();
        assert!(db.profile_is_empty("a").unwrap());
        assert!(db.profile_is_empty("b").unwrap());

        let page = || PinPage {
            url: "https://a.example/".into(),
            title: "A".into(),
            favicon: None,
        };
        db.create_pin(
            &PinPlace::Space {
                space,
                parent: None,
            },
            None,
            NewPin::Tab(page()),
        )
        .unwrap();
        assert!(!db.profile_is_empty("a").unwrap());

        db.create_pin(
            &PinPlace::Favorites {
                profile: "b".into(),
            },
            None,
            NewPin::Tab(page()),
        )
        .unwrap();
        assert!(!db.profile_is_empty("b").unwrap());
    }
}
