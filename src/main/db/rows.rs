// Which row a tab is in, for the tabs that joined another's (tabs/rows.rs). A
// tab is known by its persistent ID, which it has again as Chromium restores it.

use std::collections::HashMap;

use rusqlite::params;

use super::{Db, sql};

/// How many tabs' rows are kept: those that joined one last. Nothing says that
/// a closed tab will never be opened again, so the oldest go instead.
const KEPT: i64 = 2000;

impl Db {
    /// The rows, by the tabs' persistent IDs.
    pub fn tab_rows(&self) -> Result<HashMap<String, String>, String> {
        let mut query = self
            .conn
            .prepare("SELECT tab, row FROM tab_rows")
            .map_err(sql)?;
        query
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .and_then(|rows| rows.collect())
            .map_err(sql)
    }

    /// Keeps `tab` in `row`.
    pub fn set_tab_row(&self, tab: &str, row: &str) -> Result<(), String> {
        let transaction = self.conn.unchecked_transaction().map_err(sql)?;
        // Replaced, not updated, so it is the newest again.
        transaction
            .execute(
                "INSERT OR REPLACE INTO tab_rows (tab, row) VALUES (?1, ?2)",
                params![tab, row],
            )
            .map_err(sql)?;
        transaction
            .execute(
                "DELETE FROM tab_rows WHERE rowid <=
                   (SELECT max(rowid) FROM tab_rows) - ?1",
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

    #[test]
    fn keeps_a_tabs_last_row_and_the_tabs_that_joined_last() {
        let db = test_db();
        assert!(db.tab_rows().unwrap().is_empty());
        db.set_tab_row("old", "a").unwrap();
        db.set_tab_row("moved", "a").unwrap();
        db.set_tab_row("moved", "b").unwrap();
        let rows = db.tab_rows().unwrap();
        assert_eq!(rows.get("old").map(String::as_str), Some("a"));
        assert_eq!(rows.get("moved").map(String::as_str), Some("b"));

        for tab in 1..KEPT {
            db.set_tab_row(&tab.to_string(), "c").unwrap();
        }
        let rows = db.tab_rows().unwrap();
        assert!(rows.len() <= KEPT as usize);
        assert!(!rows.contains_key("old"));
        assert!(rows.contains_key("moved"));
    }
}
