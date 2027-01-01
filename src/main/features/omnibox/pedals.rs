// Pedals: suggestions that do something rather than open a page, such as
// "Open Library" for "library". Chromium lists one under a suggestion whose
// whole text is one of its phrases, be it what was typed or a search it
// suggests. Wren's own are the table here (`OWN`), and each runs a command as a
// menu does, or one of Chromium's.

use std::rc::Rc;

use serde::Serialize;
use ts_rs::TS;
use wren::{Browser, ChromiumCommand, MainThread, Pedal};

use crate::app::{State, strings};
use crate::features::commands::{self, AppCommand, FixedCommand};
use crate::features::settings;
use crate::features::tabs::is_new_tab;
use crate::features::windows::{self, BrowserWindow, Kind, Layout};

/// What one of Wren's pedals does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    /// A command of Wren's, as a menu runs it.
    App(FixedCommand),
    /// Opens Chromium's developer tools on the active tab's page.
    DeveloperTools,
}

impl Action {
    // What Wren Runtime calls the pedal.
    fn id(self) -> &'static str {
        match self {
            Action::App(command) => command.id(),
            Action::DeveloperTools => "developer-tools",
        }
    }
}

// What a pedal needs to do something. Each says it in the table, so that a new
// one can't be listed where it does nothing by being forgotten.
#[derive(Clone, Copy)]
enum Needs {
    Nothing,
    // A browser window, in whose sidebar the Library opens.
    Library,
    // A browser window in front, whose sidebar it is.
    Sidebar,
    // A browser window in front, on a tab's page.
    Tab,
    // A page in front, a Mini Wren's too.
    Page,
    // A page with an address, which the New Tab page has not.
    Address,
    Updater,
    // That Wren may still be made the default browser.
    DefaultBrowserChoice,
}

// What there is for a pedal to act on, from the window whose omnibox lists it.
#[derive(Clone, Copy)]
struct Here {
    layout: Layout,
    mini_wren: bool,
    // A browser window is open, whose Library a Mini Wren's pedal opens.
    tabbed: bool,
    // The window draws a tab's page.
    page: bool,
    // That page has an address to copy, which the New Tab page has not.
    address: bool,
    // Wren has an updater.
    updates: bool,
    // Wren may still be made the default browser.
    default_browser: bool,
}

impl Here {
    fn of(state: &State, window: &BrowserWindow) -> Here {
        let tab = window
            .active_tab(state)
            .filter(|_| !window.is_empty_mini_wren());
        Here {
            layout: windows::layout(state),
            mini_wren: window.is_mini_wren(),
            tabbed: state.windows.last_used(Kind::Tabbed).is_some(),
            page: tab.is_some(),
            address: tab.is_some_and(|tab| !is_new_tab(&tab.url())),
            updates: state.updates.available(),
            default_browser: settings::can_set_default_browser(settings::default_browser(state)),
        }
    }

    // Whether `own` would do something. The layout is for the command's own
    // gate to say.
    fn allows(self, own: &Own) -> bool {
        let fits = match own.action {
            Action::App(command) => commands::fits_layout(&AppCommand::Fixed(command), self.layout),
            Action::DeveloperTools => true,
        };
        fits && match own.needs {
            Needs::Nothing => true,
            Needs::Library => self.tabbed,
            Needs::Sidebar => !self.mini_wren,
            Needs::Tab => self.page && !self.mini_wren,
            Needs::Page => self.page,
            Needs::Address => self.address,
            Needs::Updater => self.updates,
            Needs::DefaultBrowserChoice => self.default_browser,
        }
    }
}

/// The icon a pedal's row has: that of what it opens or does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum PedalIcon {
    Library,
    Downloads,
    Spaces,
    Settings,
    DeveloperTools,
    Link,
    Extensions,
    Window,
    Incognito,
    MiniWren,
    DuplicateTab,
    Sidebar,
    FullScreen,
    Import,
    DefaultBrowser,
    Updates,
}

// A pedal of Wren's: what it does, what it needs for that, its icon and text,
// and what is typed for it, with commas between.
struct Own {
    action: Action,
    needs: Needs,
    icon: PedalIcon,
    label: &'static str,
    phrases: &'static str,
}

const OWN: &[Own] = &[
    Own {
        action: Action::App(FixedCommand::ShowLibrary),
        needs: Needs::Library,
        icon: PedalIcon::Library,
        label: strings::address::omnibox::pedals::OPEN_LIBRARY,
        phrases: strings::address::omnibox::pedal_phrases::OPEN_LIBRARY,
    },
    Own {
        action: Action::App(FixedCommand::ShowDownloads),
        needs: Needs::Library,
        icon: PedalIcon::Downloads,
        label: strings::address::omnibox::pedals::OPEN_DOWNLOADS,
        phrases: strings::address::omnibox::pedal_phrases::OPEN_DOWNLOADS,
    },
    Own {
        action: Action::App(FixedCommand::ShowSpaces),
        needs: Needs::Library,
        icon: PedalIcon::Spaces,
        label: strings::menus::space::MANAGE,
        phrases: strings::address::omnibox::pedal_phrases::MANAGE_SPACES,
    },
    Own {
        action: Action::App(FixedCommand::ShowSettings),
        needs: Needs::Nothing,
        icon: PedalIcon::Settings,
        label: strings::address::omnibox::pedals::OPEN_SETTINGS,
        phrases: strings::address::omnibox::pedal_phrases::OPEN_SETTINGS,
    },
    Own {
        action: Action::DeveloperTools,
        needs: Needs::Page,
        icon: PedalIcon::DeveloperTools,
        label: strings::address::omnibox::pedals::DEVELOPER_TOOLS,
        phrases: strings::address::omnibox::pedal_phrases::DEVELOPER_TOOLS,
    },
    Own {
        action: Action::App(FixedCommand::CopyUrl),
        needs: Needs::Address,
        icon: PedalIcon::Link,
        label: strings::menus::edit::COPY_URL,
        phrases: strings::address::omnibox::pedal_phrases::COPY_URL,
    },
    Own {
        action: Action::App(FixedCommand::ManageExtensions),
        needs: Needs::Nothing,
        icon: PedalIcon::Extensions,
        label: strings::settings::extensions::MANAGE,
        phrases: strings::address::omnibox::pedal_phrases::MANAGE_EXTENSIONS,
    },
    Own {
        action: Action::App(FixedCommand::NewWindow),
        needs: Needs::Nothing,
        icon: PedalIcon::Window,
        label: strings::menus::file::NEW_WINDOW,
        phrases: strings::address::omnibox::pedal_phrases::NEW_WINDOW,
    },
    Own {
        action: Action::App(FixedCommand::NewIncognitoWindow),
        needs: Needs::Nothing,
        icon: PedalIcon::Incognito,
        label: strings::menus::file::NEW_INCOGNITO_WINDOW,
        phrases: strings::address::omnibox::pedal_phrases::NEW_INCOGNITO_WINDOW,
    },
    Own {
        action: Action::App(FixedCommand::NewMiniWren),
        needs: Needs::Nothing,
        icon: PedalIcon::MiniWren,
        label: strings::menus::file::NEW_MINI_WREN,
        phrases: strings::address::omnibox::pedal_phrases::NEW_MINI_WREN,
    },
    Own {
        action: Action::App(FixedCommand::DuplicateTab),
        needs: Needs::Tab,
        icon: PedalIcon::DuplicateTab,
        label: strings::menus::tab::DUPLICATE_TAB,
        phrases: strings::address::omnibox::pedal_phrases::DUPLICATE_TAB,
    },
    Own {
        action: Action::App(FixedCommand::ToggleSidebar),
        needs: Needs::Sidebar,
        icon: PedalIcon::Sidebar,
        label: strings::menus::view::TOGGLE_SIDEBAR,
        phrases: strings::address::omnibox::pedal_phrases::TOGGLE_SIDEBAR,
    },
    Own {
        action: Action::App(FixedCommand::ToggleFullScreen),
        needs: Needs::Nothing,
        icon: PedalIcon::FullScreen,
        label: strings::menus::view::TOGGLE_FULL_SCREEN,
        phrases: strings::address::omnibox::pedal_phrases::TOGGLE_FULL_SCREEN,
    },
    Own {
        action: Action::App(FixedCommand::Import),
        needs: Needs::Nothing,
        icon: PedalIcon::Import,
        label: strings::address::omnibox::pedals::IMPORT_FROM_BROWSERS,
        phrases: strings::address::omnibox::pedal_phrases::IMPORT_FROM_BROWSERS,
    },
    Own {
        action: Action::App(FixedCommand::SetDefaultBrowser),
        needs: Needs::DefaultBrowserChoice,
        icon: PedalIcon::DefaultBrowser,
        label: strings::menus::app::SET_AS_DEFAULT_BROWSER,
        phrases: strings::address::omnibox::pedal_phrases::SET_DEFAULT_BROWSER,
    },
    Own {
        action: Action::App(FixedCommand::CheckForUpdates),
        needs: Needs::Updater,
        icon: PedalIcon::Updates,
        label: strings::menus::app::CHECK_FOR_UPDATES,
        phrases: strings::address::omnibox::pedal_phrases::CHECK_FOR_UPDATES,
    },
];

// Every pedal of Wren's, as Wren Runtime takes them.
fn own_pedals() -> Vec<Pedal> {
    OWN.iter()
        .map(|own| Pedal {
            id: own.action.id().into(),
            label: own.label.into(),
            phrases: own.phrases.split(", ").map(Into::into).collect(),
        })
        .collect()
}

/// Tells Wren Runtime the pedals, once, at startup. Which of them a window
/// lists is decided as it does (`action`).
pub fn set(mt: MainThread) {
    if let Err(error) = mt.set_pedals(&[], &own_pedals()) {
        eprintln!("Wren could not set the omnibox's pedals: {error:?}");
    }
}

// The pedal of Wren's that Wren Runtime calls `id`.
fn find(id: &str) -> Option<&'static Own> {
    OWN.iter().find(|own| own.action.id() == id)
}

/// What the pedal of Wren's that Wren Runtime calls `id` does from `window`,
/// or none if it would do nothing there. Wren Runtime has one list of pedals
/// for every window, so the omnibox asks this of each it lists.
pub(super) fn action(state: &State, window: &BrowserWindow, id: &str) -> Option<Action> {
    find(id)
        .filter(|own| Here::of(state, window).allows(own))
        .map(|own| own.action)
}

/// The icon of the pedal of Wren's that Wren Runtime calls `id`.
pub fn icon(id: &str) -> Option<PedalIcon> {
    find(id).map(|own| own.icon)
}

/// Runs `action` for the omnibox that asks `browser`.
///
/// It runs later, so the page hears first that its choice is done and closes
/// the omnibox. What the action opens then has the keyboard.
pub(super) fn run(state: &Rc<State>, mt: MainThread, browser: &Browser, action: Action) {
    let (state, browser) = (state.clone(), browser.clone());
    mt.later(move |mt| match action {
        Action::App(command) => {
            commands::menu_command(&state, mt, command.id(), Some(browser));
        }
        Action::DeveloperTools => {
            if let Err(error) = browser.run_chromium_command(ChromiumCommand::DeveloperTools) {
                eprintln!("Wren could not open the developer tools: {error:?}");
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::db::LayoutMode;

    #[test]
    fn no_id_label_or_phrase_is_empty_or_used_twice() {
        let mut seen = HashSet::new();
        for pedal in own_pedals() {
            assert!(!pedal.id.is_empty() && seen.insert(format!("id {}", pedal.id)));
            assert!(!pedal.label.is_empty() && seen.insert(format!("label {}", pedal.label)));
            assert!(!pedal.phrases.is_empty());
            for phrase in &pedal.phrases {
                assert!(!phrase.is_empty() && phrase.trim() == phrase, "{phrase:?}");
                assert!(!phrase.contains(','), "{phrase:?}");
                assert!(seen.insert(format!("phrase {phrase}")), "{phrase:?}");
            }
        }
    }

    #[test]
    fn every_pedal_is_found_by_its_id() {
        for own in OWN {
            let found = find(own.action.id()).map(|own| own.action);
            assert_eq!(found, Some(own.action));
        }
        assert!(find("ClearBrowsingData").is_none());
    }

    // A browser window on a page, with everything to act on.
    const WHOLE: Here = Here {
        layout: Layout::of(LayoutMode::Vertical),
        mini_wren: false,
        tabbed: true,
        page: true,
        address: true,
        updates: true,
        default_browser: true,
    };

    // The pedals left out `here`.
    fn left_out(here: Here) -> Vec<&'static str> {
        OWN.iter()
            .filter(|own| !here.allows(own))
            .map(|own| own.action.id())
            .collect()
    }

    #[test]
    fn a_pedal_is_left_out_where_it_would_do_nothing() {
        let library = ["show-library", "show-downloads", "show-spaces"];
        assert!(left_out(WHOLE).is_empty());
        assert_eq!(
            left_out(Here {
                layout: Layout::of(LayoutMode::Stack),
                ..WHOLE
            }),
            [&library[..], &["toggle-sidebar"]].concat()
        );
        assert_eq!(
            left_out(Here {
                mini_wren: true,
                ..WHOLE
            }),
            ["duplicate-tab", "toggle-sidebar"]
        );
        assert_eq!(
            left_out(Here {
                tabbed: false,
                ..WHOLE
            }),
            library
        );
        assert_eq!(
            left_out(Here {
                address: false,
                ..WHOLE
            }),
            ["copy-url"]
        );
        assert_eq!(
            left_out(Here {
                page: false,
                address: false,
                ..WHOLE
            }),
            ["developer-tools", "copy-url", "duplicate-tab"]
        );
        assert_eq!(
            left_out(Here {
                updates: false,
                ..WHOLE
            }),
            ["check-for-updates"]
        );
        assert_eq!(
            left_out(Here {
                default_browser: false,
                ..WHOLE
            }),
            ["set-default-browser"]
        );
    }
}
