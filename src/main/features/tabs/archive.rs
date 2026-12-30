// Archiving: a tab left unused for as long as the user's setting says
// (db/settings.rs) is closed. What a window shows is never archived, nor is
// a pin's tab: only a Browser's listed tabs in the background, looked over
// every minute (unused.rs), and as the setting changes.

use super::closes::{self, CloseOptions};
use super::{roles, unused};
use crate::app::State;
use crate::features::analytics::{self, Event};

/// Closes each listed tab that has gone unused for longer than the setting
/// says.
pub fn archive_due(state: &State) {
    let after = match state.db.settings() {
        Ok(settings) => settings.archive_after.duration(),
        Err(error) => return eprintln!("Wren archived no tabs: {error}"),
    };
    let mut count = 0;
    for (browser, rows) in unused::rows(state, after, |tab| roles::is_listed(state, tab)) {
        let due = rows.concat();
        match closes::try_close(state, &browser, &due, CloseOptions::best_effort()) {
            Ok(()) => count += due.len(),
            Err(error) => eprintln!("Wren archived no tabs: {error:?}"),
        }
    }
    if count > 0 {
        analytics::record(state, Event::TabsArchived { count });
    }
}
