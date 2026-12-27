// The app icon's menu (the Dock's on a Mac), above the system's items: new
// windows, as the File menu opens them. `App::menu_command` hears them as it
// hears the File menu's. Onboarding has none: the browser is not the user's
// until they are through it.

use wren::{MainThread, MenuItem};

use crate::app::strings;
use crate::features::commands::FixedCommand;

/// Sets the app icon's menu: its items, or none while onboarding.
pub fn set_icon_menu(mt: MainThread, onboarding: bool) {
    let items = if onboarding {
        vec![]
    } else {
        vec![
            MenuItem::item(
                FixedCommand::NewWindow.id(),
                strings::menus::file::NEW_WINDOW,
            ),
            MenuItem::item(
                FixedCommand::NewIncognitoWindow.id(),
                strings::menus::file::NEW_INCOGNITO_WINDOW,
            ),
        ]
    };
    if let Err(error) = mt.set_dock_menu(&items) {
        eprintln!("Wren took no Dock menu: {error:?}");
    }
}
