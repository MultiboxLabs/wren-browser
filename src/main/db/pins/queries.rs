// Database reads and writes for pins (`Db` methods and `insert_pin`).

use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension, ToSql, Transaction, params};

use super::place::{
    close_gap, descendants, kept_spot, make_room, position_at, resolve, sibling_count, spot,
};
use super::{
    COLUMNS, Kept, NewPin, PinId, PinLayout, PinPage, PinPlace, PinRow, PinTotals, RawKind, build,
    clamp_ratio, kept, trimmed,
};
use crate::db::{Db, SpaceId, now, sql};

// The pages of the pins `filter` picks, each pin's in order.
fn pages(
    conn: &Connection,
    filter: &str,
    value: impl ToSql,
) -> Result<HashMap<PinId, Vec<PinPage>>, String> {
    let mut query = conn
        .prepare(&format!(
            "SELECT pin_id, url, title, favicon FROM pin_pages
             WHERE pin_id IN (SELECT id FROM pins WHERE {filter}) ORDER BY pin_id, side"
        ))
        .map_err(sql)?;
    let found = query
        .query_map([value], |row| {
            let page = PinPage {
                url: row.get(1)?,
                title: row.get(2)?,
                favicon: row.get(3)?,
            };
            Ok((row.get::<_, PinId>(0)?, page))
        })
        .map_err(sql)?;
    let mut grouped: HashMap<PinId, Vec<PinPage>> = HashMap::new();
    for each in found {
        let (id, page) = each.map_err(sql)?;
        grouped.entry(id).or_default().push(page);
    }
    Ok(grouped)
}

impl Db {
    /// A profile's favourites, in order.
    pub fn favorites(&self, profile: &str) -> Result<Vec<PinRow>, String> {
        self.pin_tree("profile_id = ?1 AND space_id IS NULL", profile)
    }

    /// A space's pins, at the top, in order, each folder with what is in it.
    pub fn space_pins(&self, space: SpaceId) -> Result<Vec<PinRow>, String> {
        self.pin_tree("space_id = ?1", space)
    }

    /// A profile's favourites that each window keeps open, in order.
    pub fn warm_favorites(&self, profile: &str) -> Result<Vec<PinId>, String> {
        self.conn
            .prepare_cached(
                "SELECT id FROM pins
                 WHERE profile_id = ?1 AND space_id IS NULL AND keep_warm ORDER BY position",
            )
            .and_then(|mut query| query.query_map([profile], |row| row.get(0))?.collect())
            .map_err(sql)
    }

    /// Whether a pin is a favourite that each window keeps open.
    pub fn is_pin_kept_warm(&self, id: PinId) -> Result<bool, String> {
        self.conn
            .prepare_cached(
                "SELECT EXISTS (SELECT 1 FROM pins WHERE id = ?1 AND space_id IS NULL AND keep_warm)",
            )
            .and_then(|mut query| query.query_row([id], |row| row.get(0)))
            .map_err(sql)
    }

    /// Has each window keep a favourite open, or no longer.
    pub fn set_pin_keep_warm(&self, id: PinId, on: bool) -> Result<(), String> {
        let changed = self
            .conn
            .execute(
                "UPDATE pins SET keep_warm = ?2 WHERE id = ?1 AND space_id IS NULL",
                params![id, on],
            )
            .map_err(sql)?;
        match changed {
            0 => Err("That pin is not a favourite.".into()),
            _ => Ok(()),
        }
    }

    /// How many pins there are in every profile, folders not among them.
    pub fn pin_totals(&self) -> Result<PinTotals, String> {
        self.conn
            .query_row(
                "SELECT COUNT(*) - COUNT(space_id), COUNT(space_id) FROM pins
                 WHERE kind != 'folder'",
                [],
                |row| {
                    Ok(PinTotals {
                        favorites: row.get::<_, i64>(0)? as usize,
                        in_spaces: row.get::<_, i64>(1)? as usize,
                    })
                },
            )
            .map_err(sql)
    }

    // The pins `filter` picks, as a tree.
    fn pin_tree(&self, filter: &str, value: impl ToSql) -> Result<Vec<PinRow>, String> {
        let rows: Vec<Kept> = self
            .conn
            .prepare(&format!(
                "SELECT {COLUMNS} FROM pins WHERE {filter} ORDER BY position"
            ))
            .and_then(|mut query| query.query_map([&value], kept)?.collect())
            .map_err(sql)?;
        let mut pin_pages = pages(&self.conn, filter, &value)?;
        Ok(build(&rows, None, &mut pin_pages))
    }

    /// Makes a pin in `place`, at `index` among the pins there (None, or one
    /// past the last: last), and answers its ID.
    pub fn create_pin(
        &self,
        place: &PinPlace,
        index: Option<usize>,
        pin: NewPin,
    ) -> Result<PinId, String> {
        let transaction = self.conn.unchecked_transaction().map_err(sql)?;
        let id = insert_pin(&transaction, place, index, pin, None)?;
        transaction.commit().map_err(sql)?;
        Ok(id)
    }

    /// Names a pin, or, with no name, lets it go by its page's title again.
    /// A folder keeps a name.
    pub fn rename_pin(&self, id: PinId, name: Option<&str>) -> Result<(), String> {
        let name = name.and_then(trimmed);
        if kept_spot(&self.conn, id)?.kind == RawKind::Folder && name.is_none() {
            return Err("A folder needs a name.".into());
        }
        self.conn
            .execute("UPDATE pins SET name = ?2 WHERE id = ?1", params![id, name])
            .map(drop)
            .map_err(sql)
    }

    /// Opens a folder, or closes it.
    pub fn set_folder_open(&self, id: PinId, open: bool) -> Result<(), String> {
        if kept_spot(&self.conn, id)?.kind != RawKind::Folder {
            return Err("That pin is not a folder.".into());
        }
        self.conn
            .execute("UPDATE pins SET open = ?2 WHERE id = ?1", params![id, open])
            .map(drop)
            .map_err(sql)
    }

    /// A pin by its ID, with its profile and, for a space's, its space. A
    /// folder comes without what is in it.
    pub fn pin(&self, id: PinId) -> Result<Option<(String, Option<SpaceId>, PinRow)>, String> {
        let found = self
            .conn
            .query_row(
                &format!("SELECT {COLUMNS}, profile_id, space_id FROM pins WHERE id = ?1"),
                [id],
                |row| Ok((kept(row)?, row.get::<_, String>(8)?, row.get(9)?)),
            )
            .optional()
            .map_err(sql)?;
        let Some((mut row, profile, space)) = found else {
            return Ok(None);
        };
        // Built as the one pin at the top.
        row.parent = None;
        let mut pin_pages = pages(&self.conn, "id = ?1", id)?;
        let built = build(&[row], None, &mut pin_pages).pop();
        Ok(built.map(|pin| (profile, space, pin)))
    }

    /// Where a pin is, and its index there; None if it is gone.
    pub fn pin_place(&self, id: PinId) -> Result<Option<(PinPlace, usize)>, String> {
        Ok(spot(&self.conn, id)?.map(|spot| {
            let place = match spot.space {
                Some(space) => PinPlace::Space {
                    space,
                    parent: spot.parent,
                },
                None => PinPlace::Favorites {
                    profile: spot.profile,
                },
            };
            (place, spot.position as usize)
        }))
    }

    /// Makes a pin's page on `side` another: its address, title and favicon.
    pub fn set_pin_page(&self, id: PinId, side: usize, page: &PinPage) -> Result<(), String> {
        let changed = self
            .conn
            .execute(
                "UPDATE pin_pages SET url = ?3, title = ?4, favicon = ?5
                 WHERE pin_id = ?1 AND side = ?2",
                params![id, side as i64, page.url, page.title, page.favicon],
            )
            .map_err(sql)?;
        match changed {
            0 => Err("That pin has no such page.".into()),
            _ => Ok(()),
        }
    }

    /// Keeps the title and favicon a pin's page shows now, its address
    /// unchanged. Answers whether they were not kept so already. Kept prepared,
    /// as is when a pin was last used: both change as the user goes from tab to
    /// tab, and as an open pin's title does.
    pub fn set_pin_look(
        &self,
        id: PinId,
        side: usize,
        title: &str,
        favicon: Option<&[u8]>,
    ) -> Result<bool, String> {
        self.conn
            .prepare_cached(
                "UPDATE pin_pages SET title = ?3, favicon = ?4
                 WHERE pin_id = ?1 AND side = ?2 AND (title IS NOT ?3 OR favicon IS NOT ?4)",
            )
            .and_then(|mut update| update.execute(params![id, side as i64, title, favicon]))
            .map(|changed| changed > 0)
            .map_err(sql)
    }

    /// Keeps when a pin was last used, in Unix seconds.
    pub fn set_pin_active(&self, id: PinId, at: i64) -> Result<(), String> {
        self.conn
            .prepare_cached("UPDATE pins SET last_active = ?2 WHERE id = ?1")
            .and_then(|mut update| update.execute(params![id, at]))
            .map(drop)
            .map_err(sql)
    }

    /// Keeps a split pin's layout and ratio, and, `swapped`, its two pages
    /// the other way round.
    pub fn set_pin_split(
        &self,
        id: PinId,
        layout: PinLayout,
        ratio: f64,
        swapped: bool,
    ) -> Result<(), String> {
        let ratio = clamp_ratio(ratio);
        let transaction = self.conn.unchecked_transaction().map_err(sql)?;
        let changed = transaction
            .execute(
                "UPDATE pins SET layout = ?2, ratio = ?3 WHERE id = ?1 AND kind = 'split'",
                params![id, layout.text(), ratio],
            )
            .map_err(sql)?;
        if changed == 0 {
            return Err("That pin is not a split.".into());
        }
        // The pages swap what they hold, not their sides, which would each
        // be the other's for a moment, as their key refuses.
        if swapped {
            let swapped_pages = pages(&transaction, "id = ?1", id)?
                .remove(&id)
                .unwrap_or_default();
            if swapped_pages.len() != 2 {
                return Err("That split pin does not have both pages.".into());
            }
            for (side, page) in swapped_pages.iter().rev().enumerate() {
                transaction
                    .execute(
                        "UPDATE pin_pages SET url = ?3, title = ?4, favicon = ?5
                         WHERE pin_id = ?1 AND side = ?2",
                        params![id, side as i64, page.url, page.title, page.favicon],
                    )
                    .map_err(sql)?;
            }
        }
        transaction.commit().map_err(sql)
    }

    /// Moves a pin to `index` (None, or one past the last: last) among the
    /// pins of `to`, of its profile or another, the pins of both places
    /// closing up, and returns its ID and those of everything in it. A
    /// folder takes all in it to the profile and space it goes to, and never
    /// goes to the favourites or into itself. A favourite that goes to a
    /// space is kept warm no longer.
    pub fn move_pin(
        &self,
        id: PinId,
        to: &PinPlace,
        index: Option<usize>,
    ) -> Result<Vec<PinId>, String> {
        let transaction = self.conn.unchecked_transaction().map_err(sql)?;
        let from = kept_spot(&transaction, id)?;
        let (to_profile, to_space, to_parent) = resolve(&transaction, to)?;
        if from.kind == RawKind::Folder && to_space.is_none() {
            return Err("A folder can only be among a space's pins.".into());
        }
        let moving = descendants(&transaction, id)?;
        if to_parent.is_some_and(|parent| moving.contains(&parent)) {
            return Err("A folder can't go into itself.".into());
        }
        close_gap(&transaction, &from)?;
        let count = sibling_count(&transaction, &to_profile, to_space, to_parent, Some(id))?;
        let position = position_at(index, count);
        let place = (to_profile.as_str(), to_space, to_parent);
        make_room(&transaction, place, position, Some(id))?;
        transaction
            .execute(
                "UPDATE pins SET profile_id = ?2, space_id = ?3, parent_id = ?4, position = ?5,
                                 keep_warm = keep_warm AND ?3 IS NULL
                 WHERE id = ?1",
                params![id, to_profile, to_space, to_parent, position],
            )
            .map_err(sql)?;
        // What is in a folder goes to its profile and space with it.
        for each in moving.iter().filter(|each| **each != id) {
            transaction
                .execute(
                    "UPDATE pins SET profile_id = ?2, space_id = ?3 WHERE id = ?1",
                    params![each, to_profile, to_space],
                )
                .map_err(sql)?;
        }
        transaction.commit().map_err(sql)?;
        Ok(moving)
    }

    /// Makes a split pin a tab pin of its page on `side` (0 or 1), as its
    /// tabs stop being a split.
    pub fn split_to_tab(&self, id: PinId, side: usize) -> Result<(), String> {
        if side > 1 {
            return Err("That pin has no such page.".into());
        }
        let transaction = self.conn.unchecked_transaction().map_err(sql)?;
        let changed = transaction
            .execute(
                "UPDATE pins SET kind = 'tab', layout = NULL, ratio = NULL
                 WHERE id = ?1 AND kind = 'split'",
                [id],
            )
            .map_err(sql)?;
        if changed == 0 {
            return Err("That pin is not a split.".into());
        }
        transaction
            .execute(
                "DELETE FROM pin_pages WHERE pin_id = ?1 AND side != ?2",
                params![id, side as i64],
            )
            .map_err(sql)?;
        transaction
            .execute("UPDATE pin_pages SET side = 0 WHERE pin_id = ?1", [id])
            .map_err(sql)?;
        transaction.commit().map_err(sql)
    }

    /// Makes a tab pin a split of its page and `page`, on `side` of it (0:
    /// first), laid out as `layout` says, and even.
    pub fn tab_to_split(
        &self,
        id: PinId,
        side: usize,
        layout: PinLayout,
        page: &PinPage,
    ) -> Result<(), String> {
        let transaction = self.conn.unchecked_transaction().map_err(sql)?;
        let changed = transaction
            .execute(
                "UPDATE pins SET kind = 'split', layout = ?2, ratio = 0.5
                 WHERE id = ?1 AND kind = 'tab'",
                params![id, layout.text()],
            )
            .map_err(sql)?;
        if changed == 0 {
            return Err("That pin is not a tab.".into());
        }
        transaction
            .execute(
                "UPDATE pin_pages SET side = ?2 WHERE pin_id = ?1",
                params![id, (1 - side.min(1)) as i64],
            )
            .map_err(sql)?;
        transaction
            .execute(
                "INSERT INTO pin_pages (pin_id, side, url, title, favicon) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![id, side.min(1) as i64, page.url, page.title, page.favicon],
            )
            .map_err(sql)?;
        transaction.commit().map_err(sql)
    }

    /// Deletes a pin, and, for a folder, everything in it; the pins after it
    /// close the gap. Answers the IDs of every pin deleted.
    pub fn delete_pin(&self, id: PinId) -> Result<Vec<PinId>, String> {
        let transaction = self.conn.unchecked_transaction().map_err(sql)?;
        let deleted = descendants(&transaction, id)?;
        let spot = kept_spot(&transaction, id)?;
        transaction
            .execute("DELETE FROM pins WHERE id = ?1", [id])
            .map_err(sql)?;
        close_gap(&transaction, &spot)?;
        transaction.commit().map_err(sql)?;
        Ok(deleted)
    }
}

/// Makes a pin in `place` inside `transaction`, as `Db::create_pin` does;
/// db/imports.rs makes many in one. `name` is the user's for a tab or a
/// split, shown over its page's title; a folder's is its own.
pub(in crate::db) fn insert_pin(
    transaction: &Transaction,
    place: &PinPlace,
    index: Option<usize>,
    pin: NewPin,
    name: Option<&str>,
) -> Result<PinId, String> {
    let (profile, space, parent) = resolve(transaction, place)?;
    let (kind, name, layout, ratio, pin_pages) = match pin {
        NewPin::Tab(page) => (RawKind::Tab, name.and_then(trimmed), None, None, vec![page]),
        NewPin::Split {
            first,
            second,
            layout,
            ratio,
        } => (
            RawKind::Split,
            name.and_then(trimmed),
            Some(layout.text()),
            Some(clamp_ratio(ratio)),
            vec![first, second],
        ),
        NewPin::Folder { name } => {
            if space.is_none() {
                return Err("A folder can only be among a space's pins.".into());
            }
            let name = trimmed(&name).ok_or("A folder needs a name.")?;
            (RawKind::Folder, Some(name), None, None, Vec::new())
        }
    };
    let count = sibling_count(transaction, &profile, space, parent, None)?;
    let position = position_at(index, count);
    make_room(transaction, (&profile, space, parent), position, None)?;
    transaction
        .execute(
            "INSERT INTO pins (profile_id, space_id, parent_id, kind, name, layout, ratio,
                               position, created_at, last_active)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9)",
            params![
                profile,
                space,
                parent,
                kind.text(),
                name,
                layout,
                ratio,
                position,
                now()
            ],
        )
        .map_err(sql)?;
    let id = transaction.last_insert_rowid();
    for (side, page) in pin_pages.iter().enumerate() {
        transaction
            .execute(
                "INSERT INTO pin_pages (pin_id, side, url, title, favicon)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![id, side as i64, page.url, page.title, page.favicon],
            )
            .map_err(sql)?;
    }
    Ok(id)
}
