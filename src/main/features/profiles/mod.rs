// The profiles: making, renaming and deleting one, syncing Chromium's profile
// list with the database, avatar colours and default spaces, and keeping each
// loaded profile aligned with password manager and autofill settings
// (filling.rs). Chromium owns the profiles; the database keeps each one's
// spaces and pins (db/profiles.rs).

pub mod filling;

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use wren::{Error, MainThread, Profile, ProfileKind, ProfileListEntry};

use crate::app::{State, strings};
use crate::db::{DEFAULT_ICON, Db, NewSpace, Settings, SpaceTheme};
use crate::features::spaces;
use crate::features::windows;

/// The colours a profile's avatar takes, one by its ID.
const AVATARS: [&str; 7] = [
    "#6f00ff", "#0a84ff", "#30d158", "#ff9f0a", "#bf5af2", "#ff375f", "#64d2ff",
];

/// What `profiles/` keeps between calls: the filling settings and loaded
/// profiles (filling.rs), and the profile IDs seen in the last `sync`.
pub struct Profiles {
    pub(crate) filling: filling::Filling,
    listed: RefCell<HashSet<String>>,
}

impl Profiles {
    pub fn new(settings: &Settings) -> Profiles {
        Profiles {
            filling: filling::Filling::new(settings),
            listed: RefCell::default(),
        }
    }
}

/// Looks up the profile with `id` in Chromium's profile list.
pub fn entry(mt: MainThread, id: &str) -> Option<ProfileListEntry> {
    mt.profile_list().into_iter().find(|entry| entry.id == id)
}

/// Chromium keeps no colour for a profile, so its ID chooses one: the same
/// each time, and not shared by every profile. The hash is the page's old one,
/// over UTF-16 code units, so avatars keep the colour they had.
pub fn avatar(id: &str) -> &'static str {
    let hash = id.encode_utf16().fold(0u32, |hash, unit| {
        hash.wrapping_mul(31).wrapping_add(unit.into())
    });
    AVATARS[hash as usize % AVATARS.len()]
}

/// The space a profile is given when the app has none: named for it, in its
/// colour.
pub fn default_space(profile: &ProfileListEntry) -> NewSpace {
    NewSpace {
        name: match profile.name.trim() {
            "" => strings::sidebar::spaces::UNTITLED.to_owned(),
            name => name.to_owned(),
        },
        icon: DEFAULT_ICON.to_owned(),
        theme: SpaceTheme::default_for(avatar(&profile.id)),
    }
}

// `default_space`, with what onboarding chose for it, if that waits.
fn first_space_for(db: &Db, profile: &ProfileListEntry) -> NewSpace {
    let space = default_space(profile);
    let chosen = db.take_first_space();
    NewSpace {
        icon: chosen.icon.unwrap_or(space.icon),
        theme: chosen.theme.unwrap_or(space.theme),
        ..space
    }
}

/// Brings the database and loaded-profile cache in step with the profiles
/// Chromium lists: one that was listed last time and is not now is forgotten,
/// and one the database has not met is added, with no space. With no space
/// left in the app, the first listed gets one, so a window always has a space
/// to show. Returns whether anything changed in the database.
///
/// An empty list is ignored because Chromium always has at least one profile,
/// so an unloaded list never forgets anything.
pub fn sync(state: &State, listed: &[ProfileListEntry]) -> bool {
    sync_with(
        &state.db,
        &state.profiles.listed,
        Some(&state.profiles.filling),
        listed,
        Db::forget_profile,
    )
}

#[cfg(test)]
pub(crate) fn sync_in(
    db: &Db,
    listed_before: &RefCell<HashSet<String>>,
    listed: &[ProfileListEntry],
) -> bool {
    sync_with(db, listed_before, None, listed, Db::forget_profile)
}

fn sync_with(
    db: &Db,
    listed_before: &RefCell<HashSet<String>>,
    filling: Option<&filling::Filling>,
    listed: &[ProfileListEntry],
    mut forget: impl FnMut(&Db, &str) -> Result<(), String>,
) -> bool {
    if listed.is_empty() {
        return false;
    }
    let current: HashSet<String> = listed.iter().map(|profile| profile.id.clone()).collect();
    if let Some(filling) = filling {
        filling::retain_listed(filling, &current);
    }
    let mut changed = false;
    let gone: Vec<String> = listed_before
        .borrow()
        .iter()
        .filter(|id| !current.contains(*id))
        .cloned()
        .collect();
    let mut retry = Vec::new();
    for id in gone {
        match forget(db, &id) {
            Ok(()) => changed = true,
            Err(error) => {
                eprintln!("Wren could not forget a profile: {error}");
                retry.push(id);
            }
        }
    }
    let mut next = current;
    next.extend(retry);
    *listed_before.borrow_mut() = next;
    for profile in listed {
        match db.add_profile(&profile.id) {
            Ok(added) => changed |= added,
            Err(error) => eprintln!("Wren could not keep a profile: {error}"),
        }
    }
    changed | keep_a_space(db, listed.first())
}

// Gives `first`, the first profile listed, a space if the app has none left,
// in the theme chosen in onboarding if it is the first ever. Returns whether
// it gave one.
fn keep_a_space(db: &Db, first: Option<&ProfileListEntry>) -> bool {
    let Some(first) = first else {
        return false;
    };
    match db.has_spaces() {
        Ok(true) => false,
        Ok(false) => match db.create_space(&first.id, first_space_for(db, first)) {
            Ok(_) => true,
            Err(error) => {
                eprintln!("Wren could not give a profile a space: {error}");
                false
            }
        },
        Err(error) => {
            eprintln!("Wren could not read the spaces: {error}");
            false
        }
    }
}

/// Shared profile-creation funnel: asks Chromium to create a profile named
/// `name`, syncs the database with the updated profile list, broadcasts space
/// changes, and passes the new `Profile` (or Chromium's error) to `done`.
pub(crate) fn create_profile(
    state: &Rc<State>,
    mt: MainThread,
    name: &str,
    done: impl FnOnce(Result<Profile, Error>) + 'static,
) {
    let state = state.clone();
    mt.create_profile(Some(name), move |result| {
        if result.is_ok() {
            sync(&state, &mt.profile_list());
            spaces::changed(&state);
        }
        done(result);
    });
}

/// Makes a profile named `name`, with no space, and gives `done` its ID
/// once it is made.
pub fn create(
    state: &Rc<State>,
    mt: MainThread,
    name: &str,
    done: impl FnOnce(Result<String, String>) + 'static,
) {
    let name = name.trim();
    if name.is_empty() {
        return done(Err("A profile needs a name.".into()));
    }
    create_profile(state, mt, name, move |result| {
        done(
            result
                .map(|profile| profile.id())
                .map_err(|error| error.to_string()),
        );
    });
}

/// Renames profile `id`, and tells `done` once Chromium has its new name.
/// The list changing tells every window (`list_changed`).
pub fn rename(
    mt: MainThread,
    id: &str,
    name: &str,
    done: impl FnOnce(Result<(), String>) + 'static,
) {
    let name = name.trim().to_owned();
    if name.is_empty() {
        return done(Err("A profile needs a name.".into()));
    }
    mt.open_profile(Some(id), move |result| {
        done(
            result
                .and_then(|profile| profile.rename(&name))
                .map_err(|error| error.to_string()),
        );
    });
}

/// Shared profile-deletion funnel: deletes an already-opened `profile` once
/// its Browsers have closed, forgets it from the database and loaded-profile
/// cache, syncs the remaining profiles, and updates windows and menus.
pub(crate) fn delete_profile(
    state: &Rc<State>,
    mt: MainThread,
    profile: Profile,
    done: impl FnOnce(Result<(), Error>) + 'static,
) {
    let id = profile.id();
    let state = state.clone();
    profile.delete(move |result| {
        if let Err(error) = result {
            return done(Err(error));
        }
        forget_local(&state, &id);
        sync(&state, &mt.profile_list());
        windows::leave_gone_spaces(&state, None);
        windows::leave_gone_profiles(&state, mt);
        spaces::changed(&state);
        done(Ok(()));
    });
}

/// Deletes profile `id` and its data, once its Browsers have closed, and
/// its spaces with it. A page that keeps its tab open fails it.
pub fn delete(
    state: &Rc<State>,
    mt: MainThread,
    id: &str,
    done: impl FnOnce(Result<(), String>) + 'static,
) {
    let state = state.clone();
    mt.open_profile(Some(id), move |result| {
        let profile = match result {
            Ok(profile) => profile,
            Err(error) => return done(Err(error.to_string())),
        };
        delete_profile(&state, mt, profile, move |result| {
            done(result.map_err(|error| error.to_string()));
        });
    });
}

fn forget_local(state: &State, id: &str) {
    match state.db.forget_profile(id) {
        Ok(()) => {
            state.profiles.listed.borrow_mut().remove(id);
        }
        Err(error) => eprintln!("Wren could not forget a profile: {error}"),
    }
    filling::closed(state, id);
}

/// The list of profiles changed. A profile deleted elsewhere takes its
/// spaces and windows with it. One renamed is told too: the page and the
/// main menu show profiles' names.
pub fn list_changed(state: &Rc<State>, mt: MainThread) {
    if sync(state, &mt.profile_list()) {
        windows::leave_gone_spaces(state, None);
    }
    windows::leave_gone_profiles(state, mt);
    spaces::changed(state);
}

/// `profile` opened: it follows the filling settings, and keeps its session
/// data.
pub fn opened(state: &State, profile: &Profile) {
    filling::opened(state, profile);
    keep_session_data(profile);
}

// Has a profile Chromium loaded keep its session data for the next restore
// (windows/session.rs). A profile reads the setting as it loads, so this
// applies from its next load. Policy may keep it off, which is no error.
// An off-the-record or ephemeral profile has none to keep.
fn keep_session_data(profile: &Profile) {
    if profile.kind() != ProfileKind::Persistent || profile.keeps_session_data() {
        return;
    }
    match profile.set_keeps_session_data(true) {
        Ok(()) | Err(Error::NotAllowed) => {}
        Err(error) => eprintln!("Wren could not keep a profile's session data: {error:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_db as db;

    fn entry(id: &str, name: &str) -> ProfileListEntry {
        ProfileListEntry {
            id: id.into(),
            name: name.into(),
            avatar: 0,
        }
    }

    #[test]
    fn avatar_keeps_its_colour() {
        // Each from the page's old `avatar`.
        assert_eq!(avatar("Default"), AVATARS[4]);
        assert_eq!(avatar(""), AVATARS[0]);
    }

    #[test]
    fn adds_profiles_without_spaces_and_forgets_them() {
        let db = db();
        let listed = RefCell::default();
        let both = [entry("a", "Alpha"), entry("b", "Beta")];
        // The app has no space: the first profile is given one, alone.
        assert!(sync_in(&db, &listed, &both));
        assert!(!sync_in(&db, &listed, &both));
        let spaces = db.list_spaces().unwrap();
        assert_eq!(spaces.len(), 1);
        assert_eq!(spaces[0].profile, "a");
        assert_eq!(spaces[0].name, "Alpha");

        // A new profile has none, and "a" is forgotten, with the app's
        // last space: "c", first now, is given one.
        assert!(sync_in(
            &db,
            &listed,
            &[entry("c", "Gamma"), entry("b", "Beta")]
        ));
        let spaces = db.list_spaces().unwrap();
        assert_eq!(spaces.len(), 1);
        assert_eq!(spaces[0].profile, "c");
    }

    #[test]
    fn an_empty_list_forgets_only_what_was_listed() {
        let db = db();
        let listed = RefCell::default();
        db.create_space("x", default_space(&entry("x", "Unlisted")))
            .unwrap();
        assert!(!sync_in(&db, &listed, &[]));
        assert_eq!(db.list_spaces().unwrap().len(), 1);
    }

    #[test]
    fn a_profile_can_go_without_a_space_but_the_app_cannot() {
        let db = db();
        let listed = RefCell::default();
        let both = [entry("a", "Alpha"), entry("b", "Beta")];
        sync_in(&db, &listed, &both);
        let alpha = db.recent_space("a").unwrap().unwrap().id;
        let space = NewSpace {
            name: " Work ".into(),
            icon: "🛠".into(),
            theme: SpaceTheme::default_for("#0a84ff"),
        };
        let work = db.create_space("b", space).unwrap();
        assert_eq!(work.name, "Work");
        // "a"'s only space goes, and a sync does not give it another.
        db.delete_space(alpha).unwrap();
        assert!(!sync_in(&db, &listed, &both));
        assert!(db.recent_space("a").unwrap().is_none());
        // The app's last space stays.
        assert!(db.delete_space(work.id).is_err());
    }

    #[test]
    fn an_empty_list_forgets_nothing_even_if_previously_listed() {
        let db = db();
        let listed = RefCell::default();
        let filling = filling::Filling::new(&Settings::default());
        filling.mark_loaded("a");
        assert!(sync_with(
            &db,
            &listed,
            Some(&filling),
            &[entry("a", "Alpha")],
            Db::forget_profile
        ));
        assert!(!sync_with(
            &db,
            &listed,
            Some(&filling),
            &[],
            Db::forget_profile
        ));
        assert_eq!(db.list_spaces().unwrap().len(), 1);
        assert!(listed.borrow().contains("a"));
        assert!(filling.is_loaded("a"));
    }

    #[test]
    fn sync_prunes_unlisted_profiles_from_filling_loaded() {
        let db = db();
        let listed = RefCell::default();
        let filling = filling::Filling::new(&Settings::default());
        filling.mark_loaded("a");
        filling.mark_loaded("b");
        assert!(sync_with(
            &db,
            &listed,
            Some(&filling),
            &[entry("a", "Alpha"), entry("b", "Beta")],
            Db::forget_profile
        ));
        assert!(filling.is_loaded("a"));
        assert!(filling.is_loaded("b"));

        assert!(sync_with(
            &db,
            &listed,
            Some(&filling),
            &[entry("a", "Alpha")],
            Db::forget_profile
        ));
        assert!(filling.is_loaded("a"));
        assert!(!filling.is_loaded("b"));
    }

    #[test]
    fn a_failed_profile_forget_is_retried_on_the_next_sync() {
        let db = db();
        let listed = RefCell::default();
        let both = [entry("a", "Alpha"), entry("b", "Beta")];
        assert!(sync_in(&db, &listed, &both));
        db.create_space("b", default_space(&entry("b", "Beta")))
            .unwrap();

        // First sync fails to forget "b", so "b" stays in `listed` to retry.
        assert!(!sync_with(
            &db,
            &listed,
            None,
            &[entry("a", "Alpha")],
            |_, id| {
                assert_eq!(id, "b");
                Err("blocked".into())
            }
        ));
        assert!(listed.borrow().contains("b"));
        assert!(db.recent_space("b").unwrap().is_some());

        // Once deletions work again, the next sync retries and forgets "b".
        assert!(sync_in(&db, &listed, &[entry("a", "Alpha")]));
        assert!(!listed.borrow().contains("b"));
        assert!(db.recent_space("b").unwrap().is_none());
    }
}
