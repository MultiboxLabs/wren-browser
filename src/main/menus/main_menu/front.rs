// What the window in front allows of the main menu: switching spaces, which
// a window on a profile never does, the items for its tabs and spaces, which
// a dialog over it blocks, and the items for a Mini Wren's page or a peek.

use wren::MenuItem;

use super::{
    BACK, CLOSE_PEEK, CLOSE_TAB, CLOSE_WINDOW, DUPLICATE_TAB, MOVE_TAB_DOWN, MOVE_TAB_LEFT,
    MOVE_TAB_RIGHT, MOVE_TAB_TO_ROW_ABOVE, MOVE_TAB_TO_ROW_BELOW, MOVE_TAB_UP, NARROW_PAGE,
    NEW_TAB, OPEN_AS_TAB, OPEN_COMMAND_BAR, SELECT_NEXT_TAB, SELECT_PREVIOUS_TAB, SHOW_DOWNLOADS,
    SPACE, TOGGLE_ADDRESS_BAR, TOGGLE_SIDEBAR, WIDEN_PAGE,
};
use crate::app::State;
use crate::db::SpaceId;
use crate::peeks;
use crate::tabs;
use crate::windows::{self, Kind, Layout};

/// What the window in front allows of the items that act on it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Front {
    /// It switches spaces: any window but one on a profile.
    pub switching: bool,
    /// One of Chromium's dialogs blocks it (`BrowserWindow::is_blocked`).
    pub blocked: bool,
    /// The window in use is a Mini Wren, whose page Open as Tab moves; not
    /// one on the New Tab page, which is no page to move.
    pub mini_wren: bool,
    /// The window in use shows a peek, which Open as Tab expands and Escape
    /// closes.
    pub peek: bool,
    /// Go Back does something in the active tab of the window in use
    /// (`tabs::back::can_go_back`).
    pub back: bool,
    /// What browser windows have. Where their pages are in rows, Move Tab Up and
    /// Move Tab Down go between those instead, under names that say so.
    pub layout: Layout,
}

// The app's items a dialog over the window in front greys out, as Chrome
// blocks its window: what changes its tabs, its spaces or the window. New
// Window and Quit stay, and Wren greys out Chromium's commands itself.
const BLOCKED: [&str; 9] = [
    NEW_TAB,
    OPEN_COMMAND_BAR,
    CLOSE_TAB,
    CLOSE_WINDOW,
    DUPLICATE_TAB,
    MOVE_TAB_UP,
    MOVE_TAB_DOWN,
    SELECT_NEXT_TAB,
    SELECT_PREVIOUS_TAB,
];

// The app's items for pages in rows alone.
const NEED_ROWS: [&str; 6] = [
    MOVE_TAB_LEFT,
    MOVE_TAB_RIGHT,
    MOVE_TAB_TO_ROW_ABOVE,
    MOVE_TAB_TO_ROW_BELOW,
    WIDEN_PAGE,
    NARROW_PAGE,
];

// The app's items for the sidebar: the address it may have, and its Library,
// which has the downloads. A Mini Wren shows them in a browser window.
const NEED_SIDEBAR: [&str; 3] = [TOGGLE_SIDEBAR, TOGGLE_ADDRESS_BAR, SHOW_DOWNLOADS];

// What the window in front allows of the main menu.
pub(in crate::menus) fn front_menu(state: &State) -> Front {
    let window = state.windows.last_used(Kind::Tabbed);
    Front {
        switching: !window
            .as_ref()
            .is_some_and(|window| window.is_profile_window()),
        blocked: window.is_some_and(|window| window.is_blocked()),
        mini_wren: state
            .windows
            .active(Kind::Any)
            .is_some_and(|window| window.is_mini_wren() && !window.is_on_new_tab_page()),
        peek: state
            .windows
            .active(Kind::Tabbed)
            .and_then(|window| window.browser())
            .and_then(|browser| peeks::active(state, &browser))
            .is_some(),
        // The window in use alone, a Mini Wren too: none while a window of
        // no Browser, such as Settings, is key (app/commands.rs).
        back: state.windows.active(Kind::Any).is_some_and(|window| {
            window
                .browser()
                .and_then(|browser| browser.active_tab())
                .is_some_and(|tab| tabs::back::can_go_back(&window, tab))
        }),
        layout: windows::layout(state),
    }
}

// Greys out the items `front` does not allow.
pub(super) fn allow(items: &mut [MenuItem], front: Front) {
    for item in items {
        match item {
            MenuItem::Submenu { items, .. } => allow(items, front),
            MenuItem::Item { id, enabled, .. } if acts_on_front(id) => {
                *enabled = allowed(id, front);
            }
            _ => {}
        }
    }
}

// Moves the items that act on the window in front out of `items`, into
// `taken`.
pub(super) fn take_front_items(items: Vec<MenuItem>, taken: &mut Vec<MenuItem>) {
    for item in items {
        match item {
            MenuItem::Submenu { items, .. } => take_front_items(items, taken),
            MenuItem::Item { ref id, .. } if acts_on_front(id) => taken.push(item),
            _ => {}
        }
    }
}

/// Whether the main menu shows the app's item `id` enabled while `front`
/// is the window in front, or would: its key does nothing where the item
/// is greyed out, as the item's click can't.
pub fn is_allowed(id: &str, front: Front) -> bool {
    !acts_on_front(id) || allowed(id, front)
}

// Whether item `id` acts on the window in front, which allows it or not.
fn acts_on_front(id: &str) -> bool {
    id.starts_with(SPACE)
        || BLOCKED.contains(&id)
        || NEED_ROWS.contains(&id)
        || NEED_SIDEBAR.contains(&id)
        || id == OPEN_AS_TAB
        || id == CLOSE_PEEK
        || id == BACK
}

// Whether `front` allows item `id`, one that acts on it. A window on a
// profile never switches spaces, only a Mini Wren's page or a peek opens as
// a tab, Back is greyed out where it would do nothing, only tabs in rows are
// moved among them and resized, and what is for the sidebar needs one.
fn allowed(id: &str, front: Front) -> bool {
    if id == OPEN_AS_TAB {
        return front.mini_wren || front.peek;
    }
    if id == CLOSE_PEEK {
        return front.peek && !front.blocked;
    }
    if id == BACK {
        return front.back && !front.blocked;
    }
    if NEED_ROWS.contains(&id) {
        return front.layout.rows && !front.blocked;
    }
    if NEED_SIDEBAR.contains(&id) {
        return front.layout.sidebar;
    }
    !front.blocked && (front.switching || !id.starts_with(SPACE))
}

/// The ID of space `id`'s item.
pub fn space_item(id: SpaceId) -> String {
    format!("{SPACE}{id}")
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::db::LayoutMode;
    use crate::menus::main_menu::NEW_WINDOW;

    pub(in crate::menus) fn base_front() -> Front {
        Front {
            switching: true,
            blocked: false,
            mini_wren: false,
            peek: false,
            back: false,
            layout: Layout::of(LayoutMode::Vertical),
        }
    }

    #[test]
    fn is_allowed_gates_front_window_items() {
        let normal = base_front();
        assert!(!is_allowed(OPEN_AS_TAB, normal));
        assert!(!is_allowed(CLOSE_PEEK, normal));
        assert!(!is_allowed(BACK, normal));
        assert!(is_allowed(&format!("{SPACE}1"), normal));
        for id in BLOCKED {
            assert!(is_allowed(id, normal), "{id} should be allowed");
        }
        assert!(is_allowed(NEW_WINDOW, normal));

        let stack = Front {
            layout: Layout::of(LayoutMode::Stack),
            ..normal
        };
        for id in NEED_ROWS {
            assert!(!is_allowed(id, normal), "{id} is for pages in rows alone");
            assert!(is_allowed(id, stack));
        }
        for id in NEED_SIDEBAR {
            assert!(is_allowed(id, normal));
            assert!(!is_allowed(id, stack), "{id} does nothing with no sidebar");
        }

        let mini = Front {
            mini_wren: true,
            ..normal
        };
        assert!(is_allowed(OPEN_AS_TAB, mini));
        assert!(!is_allowed(CLOSE_PEEK, mini));

        let peek = Front {
            peek: true,
            back: true,
            ..normal
        };
        assert!(is_allowed(OPEN_AS_TAB, peek));
        assert!(is_allowed(CLOSE_PEEK, peek));
        assert!(is_allowed(BACK, peek));

        let profile_window = Front {
            switching: false,
            ..normal
        };
        assert!(!is_allowed(&format!("{SPACE}1"), profile_window));
        for id in BLOCKED {
            assert!(is_allowed(id, profile_window));
        }

        let blocked = Front {
            blocked: true,
            peek: true,
            back: true,
            mini_wren: false,
            switching: true,
            layout: normal.layout,
        };
        assert!(is_allowed(OPEN_AS_TAB, blocked));
        assert!(!is_allowed(CLOSE_PEEK, blocked));
        assert!(!is_allowed(BACK, blocked));
        assert!(!is_allowed(&format!("{SPACE}1"), blocked));
        for id in BLOCKED {
            assert!(!is_allowed(id, blocked), "{id} should be blocked");
        }
        assert!(is_allowed(NEW_WINDOW, blocked));
    }
}
