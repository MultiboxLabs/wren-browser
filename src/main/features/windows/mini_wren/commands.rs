// What the main menu's commands do in a Mini Wren, which has one page, and
// no tabs, sidebar or spaces.

use std::rc::Rc;

use wren::MainThread;

use crate::app::State;
use crate::features::commands::{AppCommand, FixedCommand};
use crate::features::omnibox;
use crate::features::tabs;
use crate::features::windows::{self, BrowserWindow, Kind};
use crate::ipc;

/// A main menu command in a Mini Wren. It closes, goes back, and copies its
/// address, as any window does. New Tab and Open Command Bar both open its
/// own omnibox, for its page, if it shows an address: a Mini Wren has one
/// page, so what is chosen opens there. On the New Tab page, its omnibox
/// is open already. In a Mini Wren with no address they go to the tabbed
/// window used last, which comes forward for the omnibox, as New
/// Window does always, and as Chrome's in a popup go to its last tabbed
/// window. The rest are for a window's tabs, sidebar and spaces, which a
/// Mini Wren has none of.
pub fn command(state: &Rc<State>, mt: MainThread, command: &AppCommand, window: &BrowserWindow) {
    let AppCommand::Fixed(fixed) = command else {
        return;
    };
    let tabbed = state.windows.last_used(Kind::Tabbed);
    match fixed {
        FixedCommand::CloseTab | FixedCommand::CloseWindow => windows::close(state, mt, window.id),
        FixedCommand::Back => {
            if let Err(error) = tabs::back::go_back(state, window) {
                eprintln!("Wren could not go back: {error}");
            }
        }
        FixedCommand::CopyUrl => {
            if let Some(browser) = window.browser() {
                let _ = tabs::copy_url(&browser);
            }
        }
        FixedCommand::OpenAsTab => {
            if let Err(error) = super::open_as_tab(state, mt, window.id, None) {
                eprintln!("Wren could not open the Mini Wren's page as a tab: {error}");
            }
        }
        // In the browser window: a Mini Wren has no Library.
        FixedCommand::ShowDownloads => {
            if let Some(tabbed) = tabbed {
                tabbed.page.bring_forward();
                ipc::send_reveal(&tabbed, None);
            }
        }
        FixedCommand::NewTab | FixedCommand::OpenCommandBar if window.is_on_new_tab_page() => {}
        FixedCommand::NewTab | FixedCommand::OpenCommandBar
            if window
                .mini_wren()
                .is_some_and(|mini_wren| mini_wren.address) =>
        {
            omnibox::show(window, omnibox::Target::Current, true);
        }
        FixedCommand::NewWindow => windows::new_window(state, mt, tabbed.as_deref()),
        FixedCommand::NewIncognitoWindow => {
            windows::new_incognito_window(state, mt, tabbed.as_deref())
        }
        FixedCommand::NewMiniWren => super::open_empty(state, mt),
        FixedCommand::NewTab | FixedCommand::OpenCommandBar => {
            let Some(tabbed) = tabbed else { return };
            tabbed.page.bring_forward();
            let target = match fixed {
                FixedCommand::NewTab => omnibox::Target::NewTab,
                _ => omnibox::Target::Current,
            };
            omnibox::show(&tabbed, target, true);
        }
        _ => {}
    }
}
