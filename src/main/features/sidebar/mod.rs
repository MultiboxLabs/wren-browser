// The sidebar: saving its state, and what a drop or an item's menu does to
// a tab, a group or a pin (items/). Its saved state is kept by
// db/sidebar.rs, and the page's calls are ipc/sidebar.rs's and
// ipc/items.rs's. Whether the pointer is over a floating one is the
// window's (windows/window/hover.rs).

pub mod items;

use std::path::Path;

use crate::app::State;
use crate::db::{SidebarState, SidebarStore};
use crate::features::analytics::{self, Event};

/// What `sidebar/` keeps between calls: its saved state on disk, the
/// cross-window drag tokens (items/carry.rs), and the moves to another profile
/// that wait for the user (items/crossing.rs).
pub struct Sidebar {
    store: SidebarStore,
    pub(crate) carry: items::carry::Carry,
    pub(crate) asking: items::Asking,
}

impl Sidebar {
    pub fn new(data: &Path) -> Sidebar {
        Sidebar {
            store: SidebarStore::new(data),
            carry: items::carry::Carry::default(),
            asking: items::Asking::default(),
        }
    }
}

/// Returns the sidebar state last saved on disk, if any.
pub fn load_state(state: &State) -> Option<SidebarState> {
    state.sidebar.store.load()
}

/// Saves the sidebar's state as the page has it, and counts a change of
/// whether it is docked. It is saved as its width is dragged too, which
/// counts nothing. A temporary run (recovery.rs) keeps nothing, this included.
pub fn save_state(state: &State, saved: &SidebarState) -> Result<(), String> {
    if state.db.fell_back() {
        return Ok(());
    }
    let docked = saved.is_docked();
    let toggled = state
        .sidebar
        .store
        .load()
        .is_some_and(|last| last.is_docked() != docked);
    state
        .sidebar
        .store
        .save(saved)
        .map_err(|error| error.to_string())?;
    if toggled {
        analytics::record(state, Event::SidebarToggled { docked });
    }
    Ok(())
}
