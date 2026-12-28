// The pin queries. A pin is a tab, a split or a folder the user keeps: among
// a profile's favourites, or among a space's pins, at the top or in a folder.
// It goes with its profile or its space, and a folder's go with it.

mod place;
mod queries;
#[cfg(test)]
mod tests;

use std::collections::HashMap;

use rusqlite::Row;
use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ValueRef};

use super::SpaceId;

pub(super) use queries::insert_pin;

/// A pin's ID, its row's.
pub type PinId = i64;

/// Where a pin is.
#[derive(Clone, Debug, PartialEq)]
pub enum PinPlace {
    /// Among a profile's favourites, which every space of it shows.
    Favorites { profile: String },
    /// Among a space's pins: at the top, or in a folder of them.
    Space {
        space: SpaceId,
        parent: Option<PinId>,
    },
}

/// How many pins there are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PinTotals {
    pub favorites: usize,
    pub in_spaces: usize,
}

/// A page a pin opens on, as it was when last seen.
#[derive(Clone, Debug, PartialEq)]
pub struct PinPage {
    pub url: String,
    pub title: String,
    /// PNG at 2x, as `BrowserTab::favicon_png` gives it.
    pub favicon: Option<Vec<u8>>,
}

/// How a split pin shows its two pages.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PinLayout {
    SideBySide,
    Stacked,
}

#[derive(Clone, Debug, PartialEq)]
pub enum PinKind {
    Tab(PinPage),
    Split {
        first: PinPage,
        second: PinPage,
        layout: PinLayout,
        /// The first page's share, between 0 and 1.
        ratio: f64,
    },
    Folder {
        open: bool,
        items: Vec<PinRow>,
    },
}

/// A pin as it is kept, with what is in it if it is a folder.
#[derive(Clone, Debug, PartialEq)]
pub struct PinRow {
    pub id: PinId,
    /// The user's name for it; a folder always has one.
    pub name: Option<String>,
    pub kind: PinKind,
    /// When it was last used, in Unix seconds: its tab's last active time
    /// while it was open, or else when it was made.
    pub last_active: i64,
}

/// A pin to make.
#[derive(Clone, Debug)]
pub enum NewPin {
    Tab(PinPage),
    Split {
        first: PinPage,
        second: PinPage,
        layout: PinLayout,
        ratio: f64,
    },
    Folder {
        name: String,
    },
}

impl PinLayout {
    pub(super) fn text(self) -> &'static str {
        match self {
            PinLayout::SideBySide => "side-by-side",
            PinLayout::Stacked => "stacked",
        }
    }

    pub(super) fn parse(text: Option<&str>) -> PinLayout {
        match text {
            Some("stacked") => PinLayout::Stacked,
            _ => PinLayout::SideBySide,
        }
    }
}

/// Internal representation of `pins.kind`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RawKind {
    Tab,
    Split,
    Folder,
}

impl RawKind {
    pub(super) fn text(self) -> &'static str {
        match self {
            RawKind::Tab => "tab",
            RawKind::Split => "split",
            RawKind::Folder => "folder",
        }
    }
}

impl FromSql for RawKind {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        match value.as_str()? {
            "tab" => Ok(RawKind::Tab),
            "split" => Ok(RawKind::Split),
            "folder" => Ok(RawKind::Folder),
            other => Err(FromSqlError::Other(
                format!("unknown pin kind: {other}").into(),
            )),
        }
    }
}

pub(super) const DEFAULT_RATIO: f64 = 0.5;
const MIN_RATIO: f64 = 0.05;
const MAX_RATIO: f64 = 0.95;

/// Normalises a split pin's ratio to `0.05..=0.95`, defaulting non-finite
/// values to `0.5`.
pub(super) fn clamp_ratio(ratio: f64) -> f64 {
    if ratio.is_finite() {
        ratio.clamp(MIN_RATIO, MAX_RATIO)
    } else {
        DEFAULT_RATIO
    }
}

// A pin's row, before its pages and what is in it are put with it.
pub(super) struct Kept {
    pub(super) id: PinId,
    pub(super) parent: Option<PinId>,
    pub(super) kind: RawKind,
    pub(super) name: Option<String>,
    pub(super) open: bool,
    pub(super) layout: Option<String>,
    pub(super) ratio: Option<f64>,
    pub(super) last_active: i64,
}

pub(super) const COLUMNS: &str = "id, parent_id, kind, name, open, layout, ratio, last_active";

pub(super) fn kept(row: &Row) -> rusqlite::Result<Kept> {
    Ok(Kept {
        id: row.get(0)?,
        parent: row.get(1)?,
        kind: row.get(2)?,
        name: row.get(3)?,
        open: row.get(4)?,
        layout: row.get(5)?,
        ratio: row.get(6)?,
        last_active: row.get(7)?,
    })
}

// A name as it is kept: trimmed, and none if that leaves nothing.
pub(super) fn trimmed(name: &str) -> Option<String> {
    Some(name.trim().to_owned()).filter(|name| !name.is_empty())
}

// The pins under `parent`, each with its pages and what is in it.
pub(super) fn build(
    rows: &[Kept],
    parent: Option<PinId>,
    pages: &mut HashMap<PinId, Vec<PinPage>>,
) -> Vec<PinRow> {
    rows.iter()
        .filter(|row| row.parent == parent)
        .filter_map(|row| {
            let kind = match row.kind {
                RawKind::Folder => PinKind::Folder {
                    open: row.open,
                    items: build(rows, Some(row.id), pages),
                },
                RawKind::Split => {
                    let mut sides = pages.remove(&row.id).unwrap_or_default().into_iter();
                    // A split without both its pages can't be opened: it is passed by.
                    let (Some(first), Some(second)) = (sides.next(), sides.next()) else {
                        eprintln!("Wren skipped split pin {} with missing pages.", row.id);
                        return None;
                    };
                    PinKind::Split {
                        first,
                        second,
                        layout: PinLayout::parse(row.layout.as_deref()),
                        ratio: row.ratio.map_or(DEFAULT_RATIO, clamp_ratio),
                    }
                }
                RawKind::Tab => {
                    let Some(page) = pages
                        .remove(&row.id)
                        .and_then(|found| found.into_iter().next())
                    else {
                        eprintln!("Wren skipped tab pin {} with missing page.", row.id);
                        return None;
                    };
                    PinKind::Tab(page)
                }
            };
            Some(PinRow {
                id: row.id,
                name: row.name.clone(),
                kind,
                last_active: row.last_active,
            })
        })
        .collect()
}
