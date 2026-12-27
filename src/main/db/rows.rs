// Which row a tab is in and how wide its page is there, for the tabs that joined
// another's row or were resized (tabs/rows.rs). A tab is known by its persistent
// ID, which it has again as Chromium restores it.

use std::collections::HashMap;

use rusqlite::params;

use super::{Db, sql};

/// A tab's row, by its name, and its page's width there: a share of the room its
/// row has, or none for a tab the user never resized.
#[derive(Clone, Debug, PartialEq)]
pub struct TabRow {
    pub row: String,
    pub width: Option<f64>,
}

/// How many tabs' rows are kept: those that changed last. Nothing says that
/// a closed tab will never be opened again, so the oldest go instead.
const KEPT: i64 = 2000;

impl Db {
    /// The rows, by the tabs' persistent IDs.
    pub fn tab_rows(&self) -> Result<HashMap<String, TabRow>, String> {
        let mut query = self
            .conn
            .prepare("SELECT tab, row, width FROM tab_rows")
            .map_err(sql)?;
        query
            .query_map([], |found| {
                let kept = TabRow {
                    row: found.get(1)?,
                    width: found.get(2)?,
                };
                Ok((found.get(0)?, kept))
            })
            .and_then(|rows| rows.collect())
            .map_err(sql)
    }

    /// Keeps `tab`'s row and width.
    pub fn set_tab_row(&self, tab: &str, kept: &TabRow) -> Result<(), String> {
        let transaction = self.conn.unchecked_transaction().map_err(sql)?;
        // Replaced, not updated, so it is the newest again.
        transaction
            .execute(
                "INSERT OR REPLACE INTO tab_rows (tab, row, width) VALUES (?1, ?2, ?3)",
                params![tab, kept.row, kept.width],
            )
            .map_err(sql)?;
        transaction
            .execute(
                "DELETE FROM tab_rows
                 WHERE rowid NOT IN (SELECT rowid FROM tab_rows ORDER BY rowid DESC LIMIT ?1)",
                [KEPT],
            )
            .map_err(sql)?;
        transaction.commit().map_err(sql)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::test_db;

    fn in_row(row: &str, width: Option<f64>) -> TabRow {
        TabRow {
            row: row.into(),
            width,
        }
    }

    #[test]
    fn keeps_a_tabs_last_row_and_the_tabs_that_changed_last() {
        let db = test_db();
        assert!(db.tab_rows().unwrap().is_empty());
        db.set_tab_row("old", &in_row("a", None)).unwrap();
        db.set_tab_row("moved", &in_row("a", None)).unwrap();
        db.set_tab_row("moved", &in_row("b", Some(0.75))).unwrap();
        let rows = db.tab_rows().unwrap();
        assert_eq!(rows.get("old"), Some(&in_row("a", None)));
        assert_eq!(rows.get("moved"), Some(&in_row("b", Some(0.75))));

        for tab in 1..KEPT {
            db.set_tab_row(&tab.to_string(), &in_row("c", None))
                .unwrap();
        }
        let rows = db.tab_rows().unwrap();
        assert!(rows.len() <= KEPT as usize);
        assert!(!rows.contains_key("old"));
        assert!(rows.contains_key("moved"));
    }

    #[test]
    fn updating_one_tab_many_times_keeps_other_tabs_rows() {
        let db = test_db();
        db.set_tab_row("other", &in_row("a", Some(0.5))).unwrap();
        for step in 0..=KEPT + 10 {
            db.set_tab_row("hot", &in_row("b", Some((step % 100) as f64 / 100.0)))
                .unwrap();
        }
        let rows = db.tab_rows().unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows.get("other"), Some(&in_row("a", Some(0.5))));
        assert!(rows.contains_key("hot"));
    }
}
