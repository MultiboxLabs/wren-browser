// Bookmarks, landed as pins, as Wren shows bookmarks no other way: the
// bar's as pins of their own, or in a folder, "Bookmarks Bar", from a source
// that says so, and the rest in a folder, "Other Bookmarks", in the space
// the profile used last (a new one, if it has none). A page the
// space has pinned already is left out, so bringing them over again adds
// nothing twice.

use std::rc::Rc;

use wren::ProfileListEntry;

use super::imported;
use crate::app::State;
use crate::db::SpaceId;
use crate::features::import::data::Bookmarks;
use crate::features::profiles;
use crate::ipc;

/// Lands `bookmarks` in `profile`, the bar's in a folder if
/// `bar_in_folder`, and answers how many pins it made.
pub fn land(
    state: &Rc<State>,
    profile: &ProfileListEntry,
    bookmarks: Bookmarks,
    bar_in_folder: bool,
) -> Result<usize, String> {
    let space = space_for_imports(state, profile)?;
    let pins = bookmarks
        .into_pins(bar_in_folder)
        .into_iter()
        .map(imported)
        .collect();
    let added = state.db.add_pins(space, pins)?;
    crate::features::spaces::changed(state);
    ipc::broadcast_pins(state);
    Ok(added)
}

// The space imported pins go into: the profile's most recently used space, or
// a new default space if it has none.
fn space_for_imports(state: &State, profile: &ProfileListEntry) -> Result<SpaceId, String> {
    match state.db.recent_space(&profile.id)? {
        Some(space) => Ok(space.id),
        None => Ok(state
            .db
            .create_space(&profile.id, profiles::default_space(profile))?
            .id),
    }
}
