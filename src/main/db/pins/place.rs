// Place resolution, gap closing, room making and tree helpers for `pins`.

use rusqlite::{Connection, OptionalExtension, Transaction, params};

use super::{PinId, PinPlace, RawKind};
use crate::db::{SpaceId, ensure_profile, sql};

// Where a pin is kept: its kind, and its position among the pins of its
// profile, space and folder.
pub(super) struct Spot {
    pub(super) kind: RawKind,
    pub(super) profile: String,
    pub(super) space: Option<SpaceId>,
    pub(super) parent: Option<PinId>,
    pub(super) position: i64,
}

// A place's profile, space and folder, or why a pin can't go there: a space
// or a folder that is gone, or a parent that is not a folder of the space.
pub(super) fn resolve(
    transaction: &Transaction,
    place: &PinPlace,
) -> Result<(String, Option<SpaceId>, Option<PinId>), String> {
    match place {
        PinPlace::Favorites { profile } => {
            ensure_profile(transaction, profile)?;
            Ok((profile.clone(), None, None))
        }
        PinPlace::Space { space, parent } => {
            let profile: String = transaction
                .query_row(
                    "SELECT profile_id FROM spaces WHERE id = ?1",
                    [space],
                    |row| row.get(0),
                )
                .optional()
                .map_err(sql)?
                .ok_or("That space is gone.")?;
            if let Some(parent) = parent {
                let folder: Option<(RawKind, Option<SpaceId>)> = transaction
                    .query_row(
                        "SELECT kind, space_id FROM pins WHERE id = ?1",
                        [parent],
                        |row| Ok((row.get(0)?, row.get(1)?)),
                    )
                    .optional()
                    .map_err(sql)?;
                if folder != Some((RawKind::Folder, Some(*space))) {
                    return Err("That folder is gone.".into());
                }
            }
            Ok((profile, Some(*space), *parent))
        }
    }
}

// Pin `id`'s spot, or none if it is gone.
pub(super) fn spot(conn: &Connection, id: PinId) -> Result<Option<Spot>, String> {
    conn.query_row(
        "SELECT kind, profile_id, space_id, parent_id, position FROM pins WHERE id = ?1",
        [id],
        |row| {
            Ok(Spot {
                kind: row.get(0)?,
                profile: row.get(1)?,
                space: row.get(2)?,
                parent: row.get(3)?,
                position: row.get(4)?,
            })
        },
    )
    .optional()
    .map_err(sql)
}

// Pin `id`'s spot, or why not: it is gone.
pub(super) fn kept_spot(conn: &Connection, id: PinId) -> Result<Spot, String> {
    spot(conn, id)?.ok_or_else(|| "That pin is gone.".into())
}

// The position `index` (None, or one past the last: last) is among `count`
// pins.
pub(super) fn position_at(index: Option<usize>, count: usize) -> i64 {
    index.unwrap_or(count).min(count) as i64
}

// Moves the pins after `spot` up into the gap it leaves.
pub(super) fn close_gap(conn: &Connection, spot: &Spot) -> Result<(), String> {
    conn.execute(
        "UPDATE pins SET position = position - 1
         WHERE profile_id = ?1 AND space_id IS ?2 AND parent_id IS ?3 AND position > ?4",
        params![spot.profile, spot.space, spot.parent, spot.position],
    )
    .map(drop)
    .map_err(sql)
}

// Moves the pins of a place (profile, space, folder) from `position` on down
// one, for a pin to take it, leaving `moving` (the pin moved there) as it is.
pub(super) fn make_room(
    conn: &Connection,
    (profile, space, parent): (&str, Option<SpaceId>, Option<PinId>),
    position: i64,
    moving: Option<PinId>,
) -> Result<(), String> {
    conn.execute(
        "UPDATE pins SET position = position + 1
         WHERE profile_id = ?1 AND space_id IS ?2 AND parent_id IS ?3 AND position >= ?4
           AND id IS NOT ?5",
        params![profile, space, parent, position, moving],
    )
    .map(drop)
    .map_err(sql)
}

// A pin's ID, and those of everything in it, however deep.
pub(super) fn descendants(transaction: &Transaction, id: PinId) -> Result<Vec<PinId>, String> {
    transaction
        .prepare(
            "WITH RECURSIVE under(id) AS (
               SELECT id FROM pins WHERE id = ?1
               UNION ALL SELECT pins.id FROM pins JOIN under ON pins.parent_id = under.id
             ) SELECT id FROM under",
        )
        .and_then(|mut query| query.query_map([id], |row| row.get(0))?.collect())
        .map_err(sql)
}

// How many pins a place holds, optionally excluding one pin being moved there.
pub(super) fn sibling_count(
    transaction: &Transaction,
    profile: &str,
    space: Option<SpaceId>,
    parent: Option<PinId>,
    excluding: Option<PinId>,
) -> Result<usize, String> {
    let count: i64 = transaction
        .query_row(
            "SELECT COUNT(*) FROM pins
             WHERE profile_id = ?1 AND space_id IS ?2 AND parent_id IS ?3
               AND id IS NOT ?4",
            params![profile, space, parent, excluding],
            |row| row.get(0),
        )
        .map_err(sql)?;
    Ok(count.max(0) as usize)
}
