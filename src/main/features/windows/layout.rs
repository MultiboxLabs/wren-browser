// What a browser window has as Layout Mode in Settings lays it out. The rest of
// the app asks for the one thing it goes by, and never which layout it is, so a
// new layout is a new arm here. The page has its own table, of what it draws
// (src/renderer/features/window/layout-mode.ts). A Mini Wren has none of it.

use crate::app::State;
use crate::db::LayoutMode;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    /// The sidebar, with the address field and the Library.
    pub sidebar: bool,
    /// Its pages are in rows, side by side in each (tabs/rows.rs), and each has a
    /// width of its own.
    pub rows: bool,
}

impl Layout {
    pub const fn of(mode: LayoutMode) -> Layout {
        match mode {
            LayoutMode::Vertical => Layout {
                sidebar: true,
                rows: false,
            },
            LayoutMode::Stack => Layout {
                sidebar: false,
                rows: true,
            },
        }
    }
}

/// How browser windows are laid out now.
pub fn layout(state: &State) -> Layout {
    Layout::of(state.db.layout_mode())
}
