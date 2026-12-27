// The spaces: finding the one a window opens on, making, changing, ordering
// and deleting them, and what follows a change to them. A space belongs to
// a profile, and goes when it does (db/spaces.rs keeps them). Which space a
// window shows, and switching it, is windows/'s.

use std::rc::Rc;

use wren::{Error, MainThread, Profile, ProfileListEntry};

use crate::app::State;
use crate::db::{Db, NewSpace, SpaceChange, SpaceId, SpaceRow};
use crate::features::analytics::{self, Event, SpaceField};
use crate::features::commands;
use crate::features::profiles;
use crate::features::windows::{self, Place};
use crate::ipc;

/// The profile's most recently used space, if it has one. A profile
/// Chromium has just made is not in the database yet: it is added, with
/// no space, so a window on it can be kept.
pub fn recent(state: &State, mt: MainThread, profile: &Profile) -> Option<SpaceId> {
    let id = profile.id();
    let recent = || match state.db.recent_space(&id) {
        Ok(space) => space.map(|space| space.id),
        Err(error) => {
            eprintln!("Wren could not read the spaces: {error}");
            None
        }
    };
    recent().or_else(|| {
        if profiles::sync(state, &mt.profile_list()) {
            changed(state);
        }
        recent()
    })
}

/// Every space, in the user's order, of any profile, with its name.
pub fn ordered(state: &State) -> Vec<(SpaceId, String)> {
    match state.db.list_spaces() {
        Ok(spaces) => spaces
            .into_iter()
            .map(|space| (space.id, space.name))
            .collect(),
        Err(error) => {
            eprintln!("Wren could not read the spaces: {error}");
            Vec::new()
        }
    }
}

/// Whether `space` is one of `profile`'s, and still there.
pub fn is_of(state: &State, space: SpaceId, profile: &Profile) -> bool {
    matches!(state.db.space(space), Ok(Some(row)) if row.profile == profile.id())
}

/// Whether `space` was deleted. One that can't be read is not taken for
/// deleted, as its tabs would close.
pub fn is_gone(state: &State, space: SpaceId) -> bool {
    found_gone(state.db.space(space))
}

fn found_gone<T>(found: Result<Option<T>, String>) -> bool {
    match found {
        Ok(space) => space.is_none(),
        Err(error) => {
            eprintln!("Wren could not tell whether a space is gone: {error}");
            false
        }
    }
}

/// Notes that `space` is in use now.
pub fn touch(state: &State, space: SpaceId) {
    if let Err(error) = state.db.touch_space(space) {
        eprintln!("Wren could not note a space's use: {error}");
    }
}

/// Makes a space at the end of `profile`'s, if the profile is still there.
pub fn create(
    state: &State,
    mt: MainThread,
    profile: &str,
    space: NewSpace,
) -> Result<SpaceRow, String> {
    if !mt.profile_list().iter().any(|entry| entry.id == profile) {
        return Err("That profile is gone.".to_owned());
    }
    let space = state.db.create_space(profile, space)?;
    analytics::record(state, Event::SpaceCreated);
    changed(state);
    Ok(space)
}

/// Changes what `change` has of space `id`, and gives it as it is now.
pub fn update(state: &State, id: SpaceId, change: SpaceChange) -> Result<SpaceRow, String> {
    let fields = changed_fields(&change);
    let space = state.db.update_space(id, change)?;
    for field in fields {
        analytics::record(state, Event::SpaceCustomized { field });
    }
    changed(state);
    Ok(space)
}

fn changed_fields(change: &SpaceChange) -> Vec<SpaceField> {
    [
        (change.name.is_some(), SpaceField::Name),
        (change.icon.is_some(), SpaceField::Icon),
        (change.theme.is_some(), SpaceField::Theme),
    ]
    .into_iter()
    .filter_map(|(changed, field)| changed.then_some(field))
    .collect()
}

/// Moves space `id` to its place among every space, of any profile.
pub fn reorder(state: &State, id: SpaceId, index: usize) -> Result<(), String> {
    state.db.move_space(id, index)?;
    changed(state);
    Ok(())
}

/// Deletes `space` once its Browsers, in every window, have closed with
/// their tabs, all or none: a page's "Leave site?" asks first, its window
/// switching to the space to show it (windows/switch.rs), and Stay keeps
/// the space. Then each window on it switches to the most recently used
/// space of its profile left. `done` hears how it ended. The app's last
/// space is refused before anything closes.
pub fn delete(state: &Rc<State>, space: SpaceId, done: impl FnOnce(Result<(), String>) + 'static) {
    let profile = match state.db.space(space) {
        Ok(Some(row)) => row.profile,
        Ok(None) => return done(Err("That space is gone.".into())),
        Err(error) => return done(Err(error)),
    };
    match state.db.list_spaces() {
        Ok(spaces) if spaces.len() <= 1 => {
            return done(Err("Wren needs at least one space.".into()));
        }
        Ok(_) => {}
        Err(error) => return done(Err(error)),
    }
    let place = Place::Space(space);
    let weak = Rc::downgrade(state);
    let delete = move || {
        let state = weak.upgrade().ok_or("Wren is quitting.")?;
        state.db.delete_space(space)?;
        analytics::record(&state, Event::SpaceDeleted);
        windows::leave_gone_spaces(&state, Some(&profile));
        changed(&state);
        Ok(())
    };
    windows::close_place(state, &place, move |result| {
        done(match result {
            Ok(()) => delete(),
            Err(Error::Cancelled) => Err("A page kept the space open.".into()),
            Err(error) => Err(format!("Wren could not close the space's tabs: {error:?}")),
        })
    });
}

/// Returns `profile`'s most recently used space, or creates its default space
/// and broadcasts `spaces::changed` so windows and menus hear of it even if a
/// subsequent import step fails.
pub fn ensure_default(state: &State, profile: &ProfileListEntry) -> Result<SpaceId, String> {
    match state.db.recent_space(&profile.id)? {
        Some(space) => Ok(space.id),
        None => {
            let space = state
                .db
                .create_space(&profile.id, profiles::default_space(profile))?;
            changed(state);
            Ok(space.id)
        }
    }
}

/// Deletes each space in `ids` that has no pins and no open or opening
/// Browser, then moves any window showing a deleted space to another of
/// `profile`'s. Callers broadcast `spaces::changed` once their batch
/// completes.
pub fn prune_empty(state: &Rc<State>, profile: &str, ids: &[SpaceId]) -> Result<bool, String> {
    let mut deleted = false;
    for &id in ids {
        let place = Place::Space(id);
        let in_use = state
            .windows
            .all()
            .iter()
            .any(|window| window.browser_of(&place).is_some() || window.is_opening(&place));
        if !in_use && state.db.space_pins(id)?.is_empty() {
            state.db.delete_space(id)?;
            deleted = true;
        }
    }
    if deleted {
        windows::leave_gone_spaces(state, Some(profile));
    }
    Ok(deleted)
}

/// The space to go to from a deleted one: `profile`'s most recently
/// used, or with none, the most recently used of all.
pub fn left(state: &State, profile: Option<&str>) -> Result<SpaceId, String> {
    left_in(&state.db, profile)
}

fn left_in(db: &Db, profile: Option<&str>) -> Result<SpaceId, String> {
    let of_profile = match profile {
        Some(profile) => db.recent_space(profile)?,
        None => None,
    };
    let next = match of_profile {
        Some(space) => Some(space),
        None => db.most_recent_space()?,
    };
    next.map(|space| space.id)
        .ok_or_else(|| "No space is left.".into())
}

/// The spaces changed, or a profile's name, which they are listed with: the
/// main menu lists them anew, every window's page is told to read them
/// again, and each window is named again, as one with no tab is named for
/// its space.
pub fn changed(state: &State) {
    if let Some(mt) = MainThread::get() {
        commands::update_main_menu(state, mt);
    }
    ipc::broadcast_spaces(state);
    for window in state.windows.all() {
        windows::update_title(state, &window);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{SpaceTheme, test_db};

    fn add_space(db: &Db, profile: &str, name: &str) -> SpaceId {
        db.create_space(
            profile,
            NewSpace {
                name: name.into(),
                icon: "lucide:orbit".into(),
                theme: SpaceTheme::default_for("#ffffff"),
            },
        )
        .unwrap()
        .id
    }

    #[test]
    fn left_in_prefers_same_profile_then_falls_back_to_most_recent_overall() {
        let db = test_db();
        assert_eq!(left_in(&db, Some("a")).unwrap_err(), "No space is left.");

        let a1 = add_space(&db, "a", "A1");
        let a2 = add_space(&db, "a", "A2");
        let b1 = add_space(&db, "b", "B1");
        db.touch_space(a2).unwrap();
        db.touch_space(b1).unwrap();

        assert_eq!(left_in(&db, Some("a")).unwrap(), a2);
        // Profile "c" has no spaces, so it falls back to most recently used overall (b1).
        assert_eq!(left_in(&db, Some("c")).unwrap(), b1);
        // None picks most recently used overall.
        assert_eq!(left_in(&db, None).unwrap(), b1);

        // After deleting a2, profile "a" picks remaining a1.
        db.delete_space(a2).unwrap();
        assert_eq!(left_in(&db, Some("a")).unwrap(), a1);
    }

    #[test]
    fn a_space_that_cannot_be_read_is_not_gone() {
        let db = test_db();
        let space = add_space(&db, "a", "A");
        add_space(&db, "a", "Kept, as the last space can't be deleted");
        assert!(!found_gone(db.space(space)));
        db.delete_space(space).unwrap();
        assert!(found_gone(db.space(space)));
        assert!(!found_gone::<SpaceRow>(Err("The disk failed.".into())));
    }

    #[test]
    fn changed_fields_lists_only_present_updates() {
        let empty = SpaceChange {
            name: None,
            icon: None,
            theme: None,
        };
        assert!(changed_fields(&empty).is_empty());

        let partial = SpaceChange {
            name: Some("Focus".into()),
            icon: None,
            theme: Some(SpaceTheme::default_for("#112233")),
        };
        assert_eq!(changed_fields(&partial).len(), 2);
    }
}
