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
    /// Whether a Chromium modal dialog or Wren dialog scrim blocks the active
    /// browser window (false when Settings, DevTools or no browser window is
    /// key).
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
    let tabbed = state.windows.last_used(Kind::Tabbed);
    let key = state.windows.active(Kind::Any);
    Front {
        switching: !tabbed
            .as_ref()
            .is_some_and(|window| window.is_profile_window()),
        // Computed from the key browser window so a modal dialog in a
        // background browser window never disables ⌘W in Settings/DevTools or
        // blocks an active Mini Wren.
        blocked: key.as_ref().is_some_and(|window| window.has_dialog()),
        mini_wren: key
            .as_ref()
            .is_some_and(|window| window.is_mini_wren() && !window.is_empty_mini_wren()),
        peek: key
            .as_ref()
            .filter(|window| !window.is_mini_wren())
            .and_then(|window| window.browser())
            .and_then(|browser| peeks::active(state, &browser))
            .is_some(),
        // Only the active window (including Mini Wren), never a window behind
        // Settings or another non-browser window.
        back: key.as_ref().is_some_and(|window| {
            window
                .browser()
                .and_then(|browser| browser.active_tab())
                .is_some_and(|tab| tabs::back::can_go_back(window, tab))
        }),
        layout: windows::layout(state),
    }
}

// Single source of truth for commands whose enabled state depends on `Front`.
// `Window` gates on front/key window state; `Layout` gates on Layout Mode (and
// modal blocking where applicable) and is also checked during menu dispatch.
enum Gate {
    Window(fn(Front) -> bool),
    Layout(fn(Front) -> bool),
}

impl Gate {
    fn allows(self, front: Front) -> bool {
        match self {
            Gate::Window(predicate) | Gate::Layout(predicate) => predicate(front),
        }
    }
}

fn gate(command: &AppCommand) -> Option<Gate> {
    match command {
        AppCommand::Space(_) => Some(Gate::Window(|front| !front.blocked && front.switching)),
        AppCommand::Favorite(_) => None,
        AppCommand::Fixed(fixed) => match fixed {
            FixedCommand::OpenAsTab => Some(Gate::Window(|front| front.mini_wren || front.peek)),
            FixedCommand::ClosePeek => Some(Gate::Window(|front| front.peek && !front.blocked)),
            FixedCommand::Back => Some(Gate::Window(|front| front.back && !front.blocked)),
            FixedCommand::MoveTabLeft
            | FixedCommand::MoveTabRight
            | FixedCommand::MoveTabToRowAbove
            | FixedCommand::MoveTabToRowBelow
            | FixedCommand::WidenPage
            | FixedCommand::NarrowPage => {
                Some(Gate::Layout(|front| front.layout.rows && !front.blocked))
            }
            FixedCommand::ToggleSidebar
            | FixedCommand::ToggleAddressBar
            | FixedCommand::ShowLibrary
            | FixedCommand::ShowDownloads
            | FixedCommand::ShowSpaces => Some(Gate::Layout(|front| front.layout.sidebar)),
            FixedCommand::NewTab
            | FixedCommand::OpenCommandBar
            | FixedCommand::CloseTab
            | FixedCommand::CloseWindow
            | FixedCommand::DuplicateTab
            | FixedCommand::MoveTabUp
            | FixedCommand::MoveTabDown
            | FixedCommand::SelectNextTab
            | FixedCommand::SelectPreviousTab => Some(Gate::Window(|front| !front.blocked)),
            FixedCommand::NewWindow
            | FixedCommand::NewIncognitoWindow
            | FixedCommand::NewMiniWren
            | FixedCommand::CopyUrl
            | FixedCommand::ToggleFullScreen
            | FixedCommand::Quit
            | FixedCommand::ManageExtensions
            | FixedCommand::ShowSettings
            | FixedCommand::SetDefaultBrowser
            | FixedCommand::Import
            | FixedCommand::ToggleUiDevtools
            | FixedCommand::ReloadUi
            | FixedCommand::ToggleQuitWarning
            | FixedCommand::CheckForUpdates
            | FixedCommand::ResetOnboarding
            | FixedCommand::OpenPeekTab
            | FixedCommand::ShowVisualiser => None,
        },
    }
}

/// Whether `command` depends on `Front` state for its enabled flag.
pub fn acts_on_front(command: &AppCommand) -> bool {
    gate(command).is_some()
}

/// Whether menu item `id` depends on `Front` state.
pub fn acts_on_front_id(id: &str) -> bool {
    AppCommand::from_id(id).is_some_and(|command| acts_on_front(&command))
}

/// Whether `command` is gated on the active Layout Mode.
pub fn is_layout_gated(command: &AppCommand) -> bool {
    matches!(gate(command), Some(Gate::Layout(_)))
}

/// Whether `layout` has what `command` acts on, such as the sidebar the
/// Library opens in, whatever the front window allows now.
pub fn fits_layout(command: &AppCommand, layout: Layout) -> bool {
    !is_layout_gated(command)
        || is_allowed(
            command,
            Front {
                layout,
                ..Front::default()
            },
        )
}

/// Whether `command` is enabled under `front`.
pub fn is_allowed(command: &AppCommand, front: Front) -> bool {
    gate(command).is_none_or(|gate| gate.allows(front))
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

    const NEED_SIDEBAR: [FixedCommand; 5] = [
        FixedCommand::ToggleSidebar,
        FixedCommand::ToggleAddressBar,
        FixedCommand::ShowLibrary,
        FixedCommand::ShowDownloads,
        FixedCommand::ShowSpaces,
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

    #[test]
    fn acts_on_front_and_is_allowed_stay_in_sync_for_every_command() {
        let mut fronts = Vec::new();
        for switching in [false, true] {
            for blocked in [false, true] {
                for mini_wren in [false, true] {
                    for peek in [false, true] {
                        for back in [false, true] {
                            for mode in [LayoutMode::Vertical, LayoutMode::Stack] {
                                fronts.push(Front {
                                    switching,
                                    blocked,
                                    mini_wren,
                                    peek,
                                    back,
                                    layout: Layout::of(mode),
                                });
                            }
                        }
                    }
                }
            }
        }
        let commands = super::super::id::tests::ALL_FIXED
            .into_iter()
            .map(AppCommand::Fixed)
            .chain([AppCommand::Space(1), AppCommand::Favorite(1)]);
        for command in commands {
            let can_be_disabled = fronts.iter().any(|front| !is_allowed(&command, *front));
            let can_be_enabled = fronts.iter().any(|front| is_allowed(&command, *front));
            assert!(
                can_be_enabled,
                "{command:?} should be enabled in some Front"
            );
            assert_eq!(
                acts_on_front(&command),
                can_be_disabled,
                "{command:?}: acts_on_front disagrees with is_allowed"
            );
        }
    }

    #[test]
    fn layout_gated_commands_match_stack_and_sidebar_commands() {
        for cmd in NEED_ROWS.into_iter().chain(NEED_SIDEBAR) {
            assert!(
                is_layout_gated(&AppCommand::Fixed(cmd)),
                "{cmd:?} should be layout-gated"
            );
        }
        for cmd in BLOCKED {
            assert!(
                !is_layout_gated(&AppCommand::Fixed(cmd)),
                "{cmd:?} should not be layout-gated"
            );
        }
        assert!(!is_layout_gated(&AppCommand::Space(1)));
        assert!(!is_layout_gated(&AppCommand::Favorite(1)));
    }
}
