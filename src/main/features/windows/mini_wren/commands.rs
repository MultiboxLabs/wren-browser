// Mini Wren-specific overrides for main-menu and shortcut commands. A Mini
// Wren has one page and no tabs, sidebar or spaces; shared window-local and
// app-wide commands (`CloseWindow`, `Back`, `CopyUrl`, `ToggleFullScreen`,
// `NewWindow`, `NewIncognitoWindow`, `NewMiniWren`, and those that open
// the Library) are dispatched once in `features/commands/`.

use std::rc::Rc;

use wren::MainThread;

use crate::app::State;
use crate::features::commands::{AppCommand, FixedCommand};
use crate::features::omnibox;
use crate::features::windows::{self, BrowserWindow};

/// Handles Mini Wren-specific command overrides (`CloseTab`, `OpenAsTab`, and
/// address-bar `NewTab`/`OpenCommandBar`).
///
/// Returns `true` when handled or when the command does not apply to a Mini
/// Wren (tabs, sidebar, spaces, favourites). Returns `false` only when an
/// address-less Mini Wren forwards `NewTab` or `OpenCommandBar` to the
/// last-used tabbed window.
pub fn command(
    state: &Rc<State>,
    mt: MainThread,
    command: &AppCommand,
    window: &BrowserWindow,
) -> bool {
    let AppCommand::Fixed(fixed) = command else {
        return true;
    };
    match fixed {
        FixedCommand::CloseTab => windows::close(state, mt, window.id),
        FixedCommand::OpenAsTab => {
            if let Err(error) = super::open_as_tab(state, mt, window.id, None) {
                eprintln!("Wren could not open the Mini Wren's page as a tab: {error}");
            }
        }
        FixedCommand::NewTab | FixedCommand::OpenCommandBar if window.is_empty_mini_wren() => {}
        FixedCommand::NewTab | FixedCommand::OpenCommandBar
            if window
                .mini_wren()
                .is_some_and(|mini_wren| mini_wren.address) =>
        {
            omnibox::show(window, omnibox::Target::Current, true);
        }
        FixedCommand::NewTab | FixedCommand::OpenCommandBar => return false,
        _ => {}
    }
    true
}
