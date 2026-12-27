// What the front window allows of the main menu and shortcuts: space
// switching, modal-dialog blocking, Mini Wren and peek actions, Back, and
// layout-specific commands.

use super::id::{AppCommand, FixedCommand};
use crate::app::State;
use crate::db::LayoutMode;
use crate::features::peeks;
use crate::features::tabs;
use crate::features::windows::{self, Kind, Layout};

/// What the front window currently allows of the commands that act on it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Front {
    /// Whether the front tabbed window can switch spaces (false for a profile window).
    pub switching: bool,
    /// Whether one of Chromium's modal dialogs blocks the front tabbed window.
    pub blocked: bool,
    /// Whether the active window is a Mini Wren with a page that can open as a tab.
    pub mini_wren: bool,
    /// Whether the active tabbed window shows a peek.
    pub peek: bool,
    /// Whether Go Back has something to do in the active window's active tab.
    pub back: bool,
    /// Active Layout Mode capabilities (sidebar vs stacked rows).
    pub layout: Layout,
}

impl Default for Front {
    fn default() -> Front {
        Front {
            switching: true,
            blocked: false,
            mini_wren: false,
            peek: false,
            back: false,
            layout: Layout::of(LayoutMode::default()),
        }
    }
}

/// Computes what the front window currently allows.
pub fn compute(state: &State) -> Front {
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
        // Only the active window (including Mini Wren), never a window behind
        // Settings or another non-browser window.
        back: state.windows.active(Kind::Any).is_some_and(|window| {
            window
                .browser()
                .and_then(|browser| browser.active_tab())
                .is_some_and(|tab| tabs::back::can_go_back(&window, tab))
        }),
        layout: windows::layout(state),
    }
}

/// Whether `command` depends on `Front` state for its enabled flag.
pub fn acts_on_front(command: &AppCommand) -> bool {
    match command {
        AppCommand::Space(_) => true,
        AppCommand::Favorite(_) => false,
        AppCommand::Fixed(fixed) => matches!(
            fixed,
            FixedCommand::NewTab
                | FixedCommand::OpenCommandBar
                | FixedCommand::CloseTab
                | FixedCommand::CloseWindow
                | FixedCommand::DuplicateTab
                | FixedCommand::MoveTabUp
                | FixedCommand::MoveTabDown
                | FixedCommand::SelectNextTab
                | FixedCommand::SelectPreviousTab
                | FixedCommand::MoveTabLeft
                | FixedCommand::MoveTabRight
                | FixedCommand::MoveTabToRowAbove
                | FixedCommand::MoveTabToRowBelow
                | FixedCommand::WidenPage
                | FixedCommand::NarrowPage
                | FixedCommand::ToggleSidebar
                | FixedCommand::ToggleAddressBar
                | FixedCommand::ShowDownloads
                | FixedCommand::OpenAsTab
                | FixedCommand::ClosePeek
                | FixedCommand::Back
        ),
    }
}

/// Whether menu item `id` depends on `Front` state.
pub fn acts_on_front_id(id: &str) -> bool {
    AppCommand::from_id(id).is_some_and(|command| acts_on_front(&command))
}

/// Whether `command` is enabled under `front`.
pub fn is_allowed(command: &AppCommand, front: Front) -> bool {
    match command {
        AppCommand::Space(_) => !front.blocked && front.switching,
        AppCommand::Favorite(_) => true,
        AppCommand::Fixed(fixed) => match fixed {
            FixedCommand::OpenAsTab => front.mini_wren || front.peek,
            FixedCommand::ClosePeek => front.peek && !front.blocked,
            FixedCommand::Back => front.back && !front.blocked,
            FixedCommand::MoveTabLeft
            | FixedCommand::MoveTabRight
            | FixedCommand::MoveTabToRowAbove
            | FixedCommand::MoveTabToRowBelow
            | FixedCommand::WidenPage
            | FixedCommand::NarrowPage => front.layout.rows && !front.blocked,
            FixedCommand::ToggleSidebar
            | FixedCommand::ToggleAddressBar
            | FixedCommand::ShowDownloads => front.layout.sidebar,
            FixedCommand::NewTab
            | FixedCommand::OpenCommandBar
            | FixedCommand::CloseTab
            | FixedCommand::CloseWindow
            | FixedCommand::DuplicateTab
            | FixedCommand::MoveTabUp
            | FixedCommand::MoveTabDown
            | FixedCommand::SelectNextTab
            | FixedCommand::SelectPreviousTab => !front.blocked,
            FixedCommand::NewWindow
            | FixedCommand::NewIncognitoWindow
            | FixedCommand::NewMiniWren
            | FixedCommand::CopyUrl
            | FixedCommand::ToggleFullScreen
            | FixedCommand::Quit
            | FixedCommand::ShowSettings
            | FixedCommand::SetDefaultBrowser
            | FixedCommand::Import
            | FixedCommand::ToggleUiDevtools
            | FixedCommand::ReloadUi
            | FixedCommand::ToggleQuitWarning
            | FixedCommand::CheckForUpdates
            | FixedCommand::ResetOnboarding
            | FixedCommand::OpenPeekTab => true,
        },
    }
}

/// Whether menu item or shortcut `id` is enabled under `front`.
pub fn is_id_allowed(id: &str, front: Front) -> bool {
    AppCommand::from_id(id).is_none_or(|command| is_allowed(&command, front))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::features::commands::space_item;

    pub(crate) fn base_front() -> Front {
        Front {
            switching: true,
            blocked: false,
            mini_wren: false,
            peek: false,
            back: false,
            layout: Layout::of(LayoutMode::Vertical),
        }
    }

    const BLOCKED: [FixedCommand; 9] = [
        FixedCommand::NewTab,
        FixedCommand::OpenCommandBar,
        FixedCommand::CloseTab,
        FixedCommand::CloseWindow,
        FixedCommand::DuplicateTab,
        FixedCommand::MoveTabUp,
        FixedCommand::MoveTabDown,
        FixedCommand::SelectNextTab,
        FixedCommand::SelectPreviousTab,
    ];

    const NEED_ROWS: [FixedCommand; 6] = [
        FixedCommand::MoveTabLeft,
        FixedCommand::MoveTabRight,
        FixedCommand::MoveTabToRowAbove,
        FixedCommand::MoveTabToRowBelow,
        FixedCommand::WidenPage,
        FixedCommand::NarrowPage,
    ];

    const NEED_SIDEBAR: [FixedCommand; 3] = [
        FixedCommand::ToggleSidebar,
        FixedCommand::ToggleAddressBar,
        FixedCommand::ShowDownloads,
    ];

    #[test]
    fn is_allowed_gates_front_window_items() {
        let normal = base_front();
        assert!(!is_id_allowed(FixedCommand::OpenAsTab.id(), normal));
        assert!(!is_id_allowed(FixedCommand::ClosePeek.id(), normal));
        assert!(!is_id_allowed(FixedCommand::Back.id(), normal));
        assert!(is_id_allowed(&space_item(1), normal));
        for cmd in BLOCKED {
            assert!(is_id_allowed(cmd.id(), normal), "{cmd:?} should be allowed");
        }
        assert!(is_id_allowed(FixedCommand::NewWindow.id(), normal));

        let stack = Front {
            layout: Layout::of(LayoutMode::Stack),
            ..normal
        };
        for cmd in NEED_ROWS {
            assert!(
                !is_id_allowed(cmd.id(), normal),
                "{cmd:?} is for pages in rows alone"
            );
            assert!(is_id_allowed(cmd.id(), stack));
        }
        for cmd in NEED_SIDEBAR {
            assert!(is_id_allowed(cmd.id(), normal));
            assert!(
                !is_id_allowed(cmd.id(), stack),
                "{cmd:?} does nothing with no sidebar"
            );
        }

        let mini = Front {
            mini_wren: true,
            ..normal
        };
        assert!(is_id_allowed(FixedCommand::OpenAsTab.id(), mini));
        assert!(!is_id_allowed(FixedCommand::ClosePeek.id(), mini));

        let peek = Front {
            peek: true,
            back: true,
            ..normal
        };
        assert!(is_id_allowed(FixedCommand::OpenAsTab.id(), peek));
        assert!(is_id_allowed(FixedCommand::ClosePeek.id(), peek));
        assert!(is_id_allowed(FixedCommand::Back.id(), peek));

        let profile_window = Front {
            switching: false,
            ..normal
        };
        assert!(!is_id_allowed(&space_item(1), profile_window));
        for cmd in BLOCKED {
            assert!(is_id_allowed(cmd.id(), profile_window));
        }

        let blocked = Front {
            blocked: true,
            peek: true,
            back: true,
            mini_wren: false,
            switching: true,
            layout: normal.layout,
        };
        assert!(is_id_allowed(FixedCommand::OpenAsTab.id(), blocked));
        assert!(!is_id_allowed(FixedCommand::ClosePeek.id(), blocked));
        assert!(!is_id_allowed(FixedCommand::Back.id(), blocked));
        assert!(!is_id_allowed(&space_item(1), blocked));
        for cmd in BLOCKED {
            assert!(
                !is_id_allowed(cmd.id(), blocked),
                "{cmd:?} should be blocked"
            );
        }
        assert!(is_id_allowed(FixedCommand::NewWindow.id(), blocked));
    }
}
