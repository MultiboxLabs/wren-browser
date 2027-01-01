// Main-menu and shortcut commands: typed command IDs (id.rs), front-window
// enablement (front.rs), cold-launch buffering, and dispatch to the owning
// parts. Toggle UI DevTools and Reload UI act directly on the active
// PageWindow via `app::with_ui_devtools_page`.

pub(crate) mod front;
mod id;

pub use front::{Front, acts_on_front_id, fits_layout, is_id_allowed};
#[cfg(test)]
pub use id::FAVORITE_PREFIX;
pub use id::{AppCommand, FixedCommand, favorite_item, space_item};

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wren::{Browser, ChromiumCommand, MainThread, ShortcutAction, ShortcutAnswer, ShortcutEvent};

use crate::app::{State, with_ui_devtools_page};
use crate::db::SpaceId;
use crate::features::omnibox;
use crate::features::onboarding;
use crate::features::peeks;
use crate::features::pins;
use crate::features::quit_warning;
use crate::features::settings;
use crate::features::shortcuts;
use crate::features::spaces;
use crate::features::tab_switcher::{self, Stepped};
use crate::features::tabs;
use crate::features::tabs::rows::{self, Toward};
use crate::features::updates;
use crate::features::visualiser;
use crate::features::windows::{self, BrowserWindow, Kind};
use crate::ipc::{self, CanvasStep, LibraryReveal};
use crate::menus;
use crate::pages;
use crate::platform::{self, PageWindow, close_other_key_window};

// What Development's Open Peek Tab opens.
const PEEK_TAB_URL: &str = "https://wrenbrowser.com";

/// What `commands/` keeps between calls: the front window's last enabled
/// state and any commands buffered before cold-launch startup finishes.
#[derive(Default)]
pub struct Commands {
    front: Cell<Front>,
    // Flips true once cold-launch startup finishes (or onboarding opens) so
    // non-Quit menu commands arriving earlier replay in order after profiles
    // and sessions are ready.
    ready: Cell<bool>,
    // Commands received before startup finishes (such as from the Windows
    // taskbar Jump List on a cold launch).
    pending: RefCell<Vec<String>>,
}

/// Computes and stores the front window's command enablement, returning it.
pub fn refresh_front(state: &State) -> Front {
    let front = front::compute(state);
    state.commands.front.set(front);
    front
}

/// Recomputes the front window's command enablement and returns `Some(front)`
/// only when it changed from the last stored value.
pub fn update_front(state: &State) -> Option<Front> {
    let front = front::compute(state);
    (state.commands.front.replace(front) != front).then_some(front)
}

// Gathers the main menu's inputs in one place for both the menu bar and the
// Windows popup menu.
fn main_menu_tree(
    state: &State,
    front: Front,
    warning: Option<wren::QuitWarningState>,
) -> (Vec<(SpaceId, String)>, Vec<wren::MenuItem>) {
    let spaces = spaces::ordered(state);
    let menu = menus::main_menu::main_menu(
        &spaces,
        front,
        state.updates.available(),
        settings::default_browser(state),
        warning,
    );
    (spaces, menu)
}

/// Sets the main menu and shortcut list for the current app state (or
/// onboarding's reduced menu and empty shortcut list while onboarding is
/// open), and keeps the app icon's menu in sync.
pub fn update_main_menu(state: &State, mt: MainThread) {
    let onboarding = onboarding::is_open(state);
    menus::set_icon_menu(mt, onboarding);
    let warning = quit_warning::setting(mt);
    if onboarding {
        let menu = menus::main_menu::onboarding_menu(settings::default_browser(state), warning);
        menus::main_menu::apply(mt, &menu);
        shortcuts::clear_list(state, mt);
        return;
    }
    let front = refresh_front(state);
    let (spaces, menu) = main_menu_tree(state, front, warning);
    menus::main_menu::apply(mt, &menu);
    shortcuts::set_list(state, mt, &menu, &spaces);
}

/// Builds the main menu arranged as a popup for platforms with no menu bar
/// (`ipc/menu.rs`), computing live enablement and Chromium command labels here
/// while keeping `menus/main_menu/popup.rs` pure.
pub fn popup_menu(state: &State, mt: MainThread, browser: Option<&Browser>) -> Vec<wren::MenuItem> {
    let front = front::compute(state);
    let (_, menu) = main_menu_tree(state, front, None);
    let runs = |command| {
        !front.blocked
            && browser.is_some_and(|browser| browser.is_chromium_command_enabled(command))
    };
    let label = |command| mt.chromium_command_label(command);
    menus::main_menu::popup_items(menu, &runs, &label)
}

/// Greys out the main menu's items the window in front does not allow, and
/// brings them back in place as the front window, active space or dialog
/// state changes.
pub fn update_front_menu(state: &State, mt: MainThread) {
    if onboarding::is_open(state) {
        return;
    }
    if let Some(front) = update_front(state) {
        menus::main_menu::update_front(mt, &spaces::ordered(state), front);
    }
}

/// Drops any cold-launch commands buffered before onboarding opened and marks
/// command dispatch ready so onboarding's own menu commands run.
pub(crate) fn ready_for_onboarding(state: &State) {
    state.commands.pending.borrow_mut().clear();
    state.commands.ready.set(true);
}

/// Pauses command dispatch while startup opens the startup profile and
/// restores sessions.
pub(crate) fn set_not_ready(state: &State) {
    state.commands.ready.set(false);
}

/// Marks startup ready and replays any cold-launch commands buffered before
/// the startup profile and sessions were ready.
pub(crate) fn replay_pending(state: &Rc<State>, mt: MainThread) {
    state.commands.ready.set(true);
    let pending = std::mem::take(&mut *state.commands.pending.borrow_mut());
    for id in pending {
        menu_command(state, mt, &id, None);
    }
}

/// Entry point for `App::menu_command`: buffers non-Quit commands until
/// startup finishes so a later command never overtakes an earlier one or runs
/// before profiles and sessions are ready.
pub(crate) fn handle_menu_command(
    state: &Rc<State>,
    mt: MainThread,
    id: &str,
    browser: Option<Browser>,
) {
    if id != FixedCommand::Quit.id() && !state.commands.ready.get() {
        state.commands.pending.borrow_mut().push(id.to_owned());
        return;
    }
    menu_command(state, mt, id, browser);
}

/// Handles a key from Wren Runtime's shortcut list (`shortcuts/list.rs`).
pub(crate) fn shortcut(state: &Rc<State>, mt: MainThread, event: &ShortcutEvent) -> ShortcutAnswer {
    if shortcuts::passes_on(state, event) {
        return ShortcutAnswer::Pass;
    }
    let id = if let Some((step, held)) = shortcuts::switcher_step(state, event) {
        // Not in `later`, as its modifiers may be released before it runs.
        match tab_switcher::step(state, step, held) {
            Stepped::Switcher => return ShortcutAnswer::Handled,
            Stepped::Command(command) => command.id(),
            Stepped::Nothing => return ShortcutAnswer::Pass,
        }
    } else if let ShortcutAction::App(id) = &event.action {
        id
    } else {
        return ShortcutAnswer::Handled;
    };
    if !is_id_allowed(id, front::compute(state)) {
        return ShortcutAnswer::Pass;
    }
    let (state, id, browser) = (state.clone(), id.to_owned(), event.browser.clone());
    mt.later(move |mt| menu_command(&state, mt, &id, browser));
    ShortcutAnswer::Handled
}

/// Runs a main-menu or popup-menu command by its ID string.
pub fn menu_command(state: &Rc<State>, mt: MainThread, id: &str, browser: Option<Browser>) {
    let Some(command) = AppCommand::from_id(id) else {
        return;
    };
    run(state, mt, command, browser);
}

fn run(state: &Rc<State>, mt: MainThread, command: AppCommand, browser: Option<Browser>) {
    let windows = &state.windows;
    // Global commands that work even before onboarding finishes.
    match command {
        AppCommand::Fixed(FixedCommand::Quit) => return mt.quit(),
        AppCommand::Fixed(FixedCommand::ToggleQuitWarning) => {
            quit_warning::toggle(mt);
            return;
        }
        AppCommand::Fixed(FixedCommand::SetDefaultBrowser) => {
            return settings::set_default_browser(state, mt, |_| {});
        }
        AppCommand::Fixed(FixedCommand::ResetOnboarding) => {
            return onboarding::reset(state, mt);
        }
        _ => {}
    }

    // Onboarding's menu only allows UI DevTools and Reload UI beyond the globals above.
    if onboarding::is_open(state) {
        if let AppCommand::Fixed(
            fixed @ (FixedCommand::ToggleUiDevtools | FixedCommand::ReloadUi),
        ) = command
        {
            run_ui_devtools_command(state, None, fixed);
        }
        return;
    }

    // Layout-gated commands (Stack row moves, sidebar actions) do nothing
    // outside a layout that supports them, even if reached via a stale menu.
    if front::is_layout_gated(&command) && !front::is_allowed(&command, front::compute(state)) {
        return;
    }

    // App-wide commands that do not depend on which window is key.
    match command {
        AppCommand::Fixed(FixedCommand::ShowSettings) => return settings::window::show(state, mt),
        AppCommand::Fixed(FixedCommand::ManageExtensions) => {
            return settings::open_link(state, mt, settings::Link::Extensions);
        }
        AppCommand::Fixed(FixedCommand::ShowVisualiser) => return visualiser::show(state, mt),
        AppCommand::Fixed(FixedCommand::CheckForUpdates) => {
            if let Some(tabbed) = windows.last_used(Kind::Tabbed) {
                tabbed.page.bring_forward();
                updates::check(state, tabbed.id);
            } else if !platform::QUITS_WITH_LAST_WINDOW {
                windows::open_recent(state, mt);
                if let Some(tabbed) = windows.last_used(Kind::Tabbed) {
                    updates::check(state, tabbed.id);
                }
            }
            return;
        }
        AppCommand::Fixed(FixedCommand::Import) => {
            return windows::show_page(state, mt, &pages::MIGRATE.url());
        }
        AppCommand::Fixed(FixedCommand::NewMiniWren) => {
            return windows::mini_wren::open_empty(state, mt);
        }
        AppCommand::Fixed(FixedCommand::ToggleAddressBar) => {
            if let Err(error) = settings::toggle_address_bar(state, mt) {
                eprintln!("Wren could not move the address bar: {error}");
            }
            return;
        }
        AppCommand::Fixed(FixedCommand::CloseTab | FixedCommand::CloseWindow)
            if close_other_key_window(windows.all().iter().map(|window| &window.page)) =>
        {
            return;
        }
        _ => {}
    }

    let key = browser
        .and_then(|browser| windows.of(&browser))
        .or_else(|| windows.active(Kind::Any));

    if let AppCommand::Fixed(fixed @ (FixedCommand::ToggleUiDevtools | FixedCommand::ReloadUi)) =
        command
    {
        run_ui_devtools_command(state, key.as_deref(), fixed);
        return;
    }

    // Shared window-local commands act identically on Mini Wren and tabbed windows.
    let target = key.clone().or_else(|| windows.last_used(Kind::Tabbed));
    match command {
        // Back acts only on the active browser window, never one behind Settings.
        AppCommand::Fixed(FixedCommand::Back) => {
            if let Some(window) = &key
                && let Err(error) = tabs::back::go_back(state, window)
            {
                eprintln!("Wren could not go back: {error}");
            }
            return;
        }
        AppCommand::Fixed(FixedCommand::CloseWindow) => {
            if let Some(window) = target {
                windows::close(state, mt, window.id);
            }
            return;
        }
        AppCommand::Fixed(FixedCommand::CopyUrl) => {
            if let Some(browser) = target.and_then(|window| window.browser())
                && let Err(error) = tabs::copy_url(&browser)
            {
                eprintln!("Wren could not copy the address: {error}");
            }
            return;
        }
        AppCommand::Fixed(FixedCommand::ToggleFullScreen) => {
            if let Some(window) = target {
                window.page.set_full_screen(!window.page.is_full_screen());
            }
            return;
        }
        _ => {}
    }

    // Commands that target a tabbed window even when a Mini Wren is key.
    let tabbed = key
        .as_ref()
        .filter(|window| !window.is_mini_wren())
        .cloned()
        .or_else(|| windows.last_used(Kind::Tabbed));
    match command {
        AppCommand::Fixed(FixedCommand::NewWindow) => {
            return windows::new_window(state, mt, tabbed.as_deref());
        }
        AppCommand::Fixed(FixedCommand::NewIncognitoWindow) => {
            return windows::new_incognito_window(state, mt, tabbed.as_deref());
        }
        AppCommand::Fixed(
            fixed @ (FixedCommand::ShowLibrary
            | FixedCommand::ShowDownloads
            | FixedCommand::ShowSpaces),
        ) => {
            if let Some(window) = tabbed {
                let section = match fixed {
                    FixedCommand::ShowDownloads => {
                        Some(LibraryReveal::Downloads { download: None })
                    }
                    FixedCommand::ShowSpaces => Some(LibraryReveal::Spaces),
                    // The section it last showed.
                    _ => None,
                };
                bring_forward_if_inactive(&window);
                ipc::send_library_reveal(&window, section);
            }
            return;
        }
        _ => {}
    }

    // Mini Wren-specific overrides (`CloseTab`, `OpenAsTab`, and address-bar
    // `NewTab`/`OpenCommandBar`); returns false only when an address-less Mini
    // Wren forwards `NewTab` or `OpenCommandBar` to the last tabbed window.
    if let Some(mini) = key.as_ref().filter(|window| window.is_mini_wren())
        && windows::mini_wren::command(state, mt, &command, mini)
    {
        return;
    }

    let Some(window) = tabbed else {
        if !platform::QUITS_WITH_LAST_WINDOW
            && matches!(
                command,
                AppCommand::Fixed(FixedCommand::NewTab | FixedCommand::OpenCommandBar)
            )
        {
            windows::open_recent(state, mt);
        }
        return;
    };

    // Even when another window (such as Settings or Mini Wren) is key, a
    // dialog-blocked tabbed window must not be brought forward or mutated by
    // commands blocked behind its modal dialog.
    if window.has_dialog()
        && !front::is_allowed(
            &command,
            front::Front {
                blocked: true,
                ..front::compute(state)
            },
        )
    {
        return;
    }

    // Must run before MoveTabUp/MoveTabDown and SelectNext/PreviousTab so
    // Stack layout navigates rows and widths on its canvas instead.
    if windows::layout(state).rows
        && let Some((step, by)) = canvas_step(&command)
    {
        return ipc::send_canvas_step(&window, step, by);
    }

    match command {
        AppCommand::Space(space) => return ipc::send_choose_space(&window, space),
        AppCommand::Favorite(number) => {
            bring_forward_if_inactive(&window);
            return pins::open_favorite(state, mt, &window, number.saturating_sub(1));
        }
        AppCommand::Fixed(FixedCommand::ToggleSidebar) => return ipc::send_toggle_sidebar(&window),
        AppCommand::Fixed(FixedCommand::NewTab) => {
            bring_forward_if_inactive(&window);
            return omnibox::show(&window, omnibox::Target::NewTab, true);
        }
        AppCommand::Fixed(FixedCommand::OpenCommandBar) => {
            bring_forward_if_inactive(&window);
            return omnibox::show(&window, omnibox::Target::Current, true);
        }
        AppCommand::Fixed(FixedCommand::CloseTab) => return windows::close_tab(state, mt, &window),
        _ => {}
    }

    let Some(browser) = window.browser() else {
        return;
    };

    match command {
        AppCommand::Fixed(FixedCommand::MoveTabUp | FixedCommand::MoveTabDown) => {
            let by = if command == AppCommand::Fixed(FixedCommand::MoveTabUp) {
                -1
            } else {
                1
            };
            if let (Some(tab), Some(place)) = (browser.active_tab(), window.place_of(&browser))
                && let Err(error) = tabs::move_by(state, mt, &place, &browser, tab, by)
            {
                eprintln!("Wren could not move the tab: {error}");
            }
        }
        AppCommand::Fixed(
            fixed @ (FixedCommand::MoveTabLeft
            | FixedCommand::MoveTabRight
            | FixedCommand::MoveTabToRowAbove
            | FixedCommand::MoveTabToRowBelow),
        ) => {
            let toward = match fixed {
                FixedCommand::MoveTabLeft => Toward::Left,
                FixedCommand::MoveTabRight => Toward::Right,
                FixedCommand::MoveTabToRowAbove => Toward::Above,
                FixedCommand::MoveTabToRowBelow => Toward::Below,
                _ => unreachable!(),
            };
            if let Some(tab) = browser.active_tab()
                && let Err(error) = rows::move_by(state, mt, &browser, tab, toward)
            {
                eprintln!("Wren could not move the tab: {error}");
            }
        }
        AppCommand::Fixed(FixedCommand::OpenAsTab) => {
            peeks::expand_active(state, &window, &browser);
        }
        AppCommand::Fixed(FixedCommand::ClosePeek) => peeks::close_active(state, &browser),
        AppCommand::Fixed(FixedCommand::OpenPeekTab) => {
            let opened = browser
                .active_tab()
                .ok_or_else(|| "There is no tab.".to_string())
                .and_then(|tab| peeks::open(state, &browser, tab, PEEK_TAB_URL));
            if let Err(error) = opened {
                eprintln!("Wren opened no peek: {error}");
            }
        }
        AppCommand::Fixed(FixedCommand::DuplicateTab) => {
            // Never the placeholder, which an empty space has in front.
            if let Some(tab) = window.active_tab(state)
                && let Err(error) = tabs::duplicate_active(state, &browser, tab)
            {
                eprintln!("Wren could not duplicate the tab: {error}");
            }
        }
        AppCommand::Fixed(FixedCommand::SelectNextTab) => {
            let _ = browser.run_chromium_command(ChromiumCommand::SelectNextTab);
        }
        AppCommand::Fixed(FixedCommand::SelectPreviousTab) => {
            let _ = browser.run_chromium_command(ChromiumCommand::SelectPreviousTab);
        }
        // Handled above before reaching browser-only dispatch.
        AppCommand::Space(_)
        | AppCommand::Favorite(_)
        | AppCommand::Fixed(
            FixedCommand::NewWindow
            | FixedCommand::NewIncognitoWindow
            | FixedCommand::NewMiniWren
            | FixedCommand::NewTab
            | FixedCommand::OpenCommandBar
            | FixedCommand::CloseTab
            | FixedCommand::CloseWindow
            | FixedCommand::CopyUrl
            | FixedCommand::WidenPage
            | FixedCommand::NarrowPage
            | FixedCommand::Back
            | FixedCommand::ToggleSidebar
            | FixedCommand::ToggleAddressBar
            | FixedCommand::ToggleFullScreen
            | FixedCommand::Quit
            | FixedCommand::ShowLibrary
            | FixedCommand::ShowDownloads
            | FixedCommand::ShowSpaces
            | FixedCommand::ManageExtensions
            | FixedCommand::ShowSettings
            | FixedCommand::SetDefaultBrowser
            | FixedCommand::Import
            | FixedCommand::ToggleUiDevtools
            | FixedCommand::ReloadUi
            | FixedCommand::ToggleQuitWarning
            | FixedCommand::CheckForUpdates
            | FixedCommand::ResetOnboarding
            | FixedCommand::ShowVisualiser,
        ) => {}
    }
}

// Brings a target tabbed window forward when it is behind Settings, behind a
// Mini Wren, or minimised.
fn bring_forward_if_inactive(window: &BrowserWindow) {
    if !window.page.is_active() {
        window.page.bring_forward();
    }
}

// What `command` does in a Stack-layout window if it acts on its canvas.
fn canvas_step(command: &AppCommand) -> Option<(CanvasStep, isize)> {
    let AppCommand::Fixed(fixed) = command else {
        return None;
    };
    Some(match fixed {
        FixedCommand::MoveTabUp => (CanvasStep::Row, -1),
        FixedCommand::MoveTabDown => (CanvasStep::Row, 1),
        FixedCommand::SelectPreviousTab => (CanvasStep::Tab, -1),
        FixedCommand::SelectNextTab => (CanvasStep::Tab, 1),
        FixedCommand::NarrowPage => (CanvasStep::Width, -1),
        FixedCommand::WidenPage => (CanvasStep::Width, 1),
        _ => return None,
    })
}

fn run_ui_devtools_command(
    state: &State,
    key: Option<&windows::BrowserWindow>,
    command: FixedCommand,
) {
    with_ui_devtools_page(state, key, |page| match command {
        FixedCommand::ReloadUi => reload_ui(page),
        _ => toggle_ui_devtools(page),
    });
}

fn toggle_ui_devtools(page: &PageWindow) {
    let web_view = &page.web_view;
    let open = web_view.state().is_ok_and(|state| state.devtools);
    let result = if open {
        web_view.close_dev_tools()
    } else {
        web_view.open_dev_tools()
    };
    if let Err(error) = result {
        eprintln!("Wren could not toggle UI DevTools: {error:?}");
    }
}

fn reload_ui(page: &PageWindow) {
    if let Err(error) = page.web_view.reload() {
        eprintln!("Wren could not reload the UI: {error:?}");
    }
}
