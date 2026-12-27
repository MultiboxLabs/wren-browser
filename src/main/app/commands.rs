// The main menu's commands, chosen or run by their keys. Each finds the
// window it is for, and hands it to the part that does it. Toggle UI
// DevTools and Reload UI are Wren Runtime's calls on a window's page, and no
// part's.

use std::rc::Rc;

use wren::{Browser, ChromiumCommand, MainThread, ShortcutAction, ShortcutAnswer, ShortcutEvent};

use super::State;
use crate::ipc::{self, CanvasStep};
use crate::menus;
use crate::omnibox;
use crate::onboarding;
use crate::pages;
use crate::peeks;
use crate::pins;
use crate::platform::{self, PageWindow, close_other_key_window};
use crate::settings;
use crate::shortcuts;
use crate::tab_switcher;
use crate::tabs;
use crate::tabs::rows::{self, Toward};
use crate::windows::{self, Kind};

// What Development's Open Peek Tab opens.
const PEEK_TAB_URL: &str = "https://wrenbrowser.com";

// A key of the shortcut list's ran (shortcuts/list.rs). Chromium runs its own
// commands, and the tab switcher steps at once (tab_switcher.rs). Any
// other of the app's runs as its item's click does, once Chromium's
// call is over. A key the list leaves to go on (`shortcuts::passes_on`), or
// whose item is greyed out, goes on as if it had none: to the page, or past
// it.
pub(super) fn shortcut(state: &Rc<State>, mt: MainThread, event: &ShortcutEvent) -> ShortcutAnswer {
    if shortcuts::passes_on(state, event) {
        return ShortcutAnswer::Pass;
    }
    // Not in `later`, as its modifiers may be let go of before it runs.
    if let Some((step, held)) = shortcuts::switcher_step(state, event) {
        return if tab_switcher::step(state, step, held) {
            ShortcutAnswer::Handled
        } else {
            ShortcutAnswer::Pass
        };
    }
    let ShortcutAction::App(id) = &event.action else {
        return ShortcutAnswer::Handled;
    };
    if !menus::is_allowed(id, state.menu_front.get()) {
        return ShortcutAnswer::Pass;
    }
    let (state, id, browser) = (state.clone(), id.clone(), event.browser.clone());
    mt.later(move |mt| menu_command(&state, mt, &id, browser));
    ShortcutAnswer::Handled
}

// The window is the one of the Browser in the key window, or the key
// window, or else the tabbed window used last; Back acts on the key
// window's alone. A Mini Wren has commands of its own
// (windows/mini_wren/commands.rs).
pub(crate) fn menu_command(state: &Rc<State>, mt: MainThread, id: &str, browser: Option<Browser>) {
    let windows = &state.windows;
    if id == menus::QUIT {
        mt.quit();
        return;
    }
    // Needs no window; the menu follows the change.
    if id == menus::TOGGLE_QUIT_WARNING {
        if !platform::HAS_QUIT_WARNING {
            return;
        }
        if let Err(error) = mt.set_quit_warning(!mt.quit_warning().on) {
            eprintln!("Wren could not change Warn Before Quitting: {error:?}");
        }
        return;
    }
    // macOS asks the user; the change that follows checks the item.
    if id == menus::SET_DEFAULT_BROWSER {
        return mt.set_default_browser(|_| {});
    }
    if id == menus::RESET_ONBOARDING {
        return onboarding::reset(state, mt);
    }
    // Onboarding's menu has nothing else of the app's but its page's
    // DevTools and Reload UI.
    if let Some(onboarding) = onboarding::window(state) {
        if id == menus::TOGGLE_UI_DEVTOOLS {
            toggle_ui_devtools(&onboarding);
        } else if id == menus::RELOAD_UI {
            reload_ui(&onboarding);
        }
        return;
    }
    // Whatever window is key, a Mini Wren too.
    if id == menus::SHOW_SETTINGS {
        return settings::window::show(state, mt);
    }
    // The tabbed window used last answers, with its update card or a
    // toast: a Mini Wren has neither.
    if id == menus::CHECK_FOR_UPDATES {
        if let Some(tabbed) = windows.last_used(Kind::Tabbed) {
            tabbed.page.bring_forward();
            state.updates.check(state, tabbed.id);
        }
        return;
    }
    // In the window the user browses in, whatever window is key, a
    // Mini Wren too (windows/show_page.rs).
    if id == menus::IMPORT {
        return windows::show_page(state, mt, &pages::MIGRATE.url());
    }
    // A window of the system's or a plain one, such as the About
    // panel, closes as it would in any app.
    if (id == menus::CLOSE_TAB || id == menus::CLOSE_WINDOW)
        && close_other_key_window(windows.all().iter().map(|window| &window.page))
    {
        return;
    }
    let key = browser
        .and_then(|browser| windows.of(&browser))
        .or_else(|| windows.active(Kind::Any));
    // The page of the key window, a Mini Wren's or the Settings window's
    // too.
    if id == menus::TOGGLE_UI_DEVTOOLS || id == menus::RELOAD_UI {
        let settings = settings::window::current(state).filter(|page| page.is_active());
        let window = key.or_else(|| windows.last_used(Kind::Tabbed));
        let page = settings
            .as_deref()
            .or_else(|| window.as_ref().map(|window| &window.page));
        if let Some(page) = page {
            if id == menus::RELOAD_UI {
                reload_ui(page);
            } else {
                toggle_ui_devtools(page);
            }
        }
        return;
    }
    // Every window's, a Mini Wren in front too.
    if id == menus::TOGGLE_ADDRESS_BAR {
        let _ = settings::toggle_address_bar(state);
        return;
    }
    if let Some(window) = key.as_ref().filter(|window| window.is_mini_wren()) {
        return windows::mini_wren::command(state, mt, id, window);
    }
    // Not in a window behind another, such as Settings: the item is greyed
    // out while no browser window is key.
    if id == menus::BACK {
        if let Some(window) = &key
            && let Err(error) = tabs::back::go_back(state, window)
        {
            eprintln!("Wren could not go back: {error}");
        }
        return;
    }
    let window = key.or_else(|| windows.last_used(Kind::Tabbed));
    // From the window it acts on, if there is one.
    if id == menus::NEW_WINDOW {
        return windows::new_window(state, mt, window.as_deref());
    }
    if id == menus::NEW_INCOGNITO_WINDOW {
        return windows::new_incognito_window(state, mt, window.as_deref());
    }
    if id == menus::NEW_MINI_WREN {
        return windows::mini_wren::open_empty(state, mt);
    }
    let Some(window) = window else {
        return;
    };
    if windows::layout(state).rows
        && let Some((step, by)) = canvas_step(id)
    {
        return ipc::send_canvas_step(&window, step, by);
    }
    // The page switches, so the sidebar slides as a press makes it. The
    // items are greyed out while a window on a profile is in front.
    if let Some(space) = id.strip_prefix(menus::SPACE).and_then(|id| id.parse().ok()) {
        return ipc::send_choose_space(&window, space);
    }
    if id == menus::CLOSE_WINDOW {
        return windows::close(state, mt, window.id);
    }
    if id == menus::TOGGLE_FULL_SCREEN {
        window.page.set_full_screen(!window.page.is_full_screen());
        return;
    }
    if id == menus::TOGGLE_SIDEBAR {
        return ipc::send_toggle_sidebar(&window);
    }
    if id == menus::SHOW_DOWNLOADS {
        return ipc::send_reveal(&window, None);
    }
    if id == menus::NEW_TAB {
        return omnibox::show(&window, omnibox::Target::NewTab, true);
    }
    if id == menus::OPEN_COMMAND_BAR {
        return omnibox::show(&window, omnibox::Target::Current, true);
    }
    if id == menus::CLOSE_TAB {
        return windows::close_tab(state, mt, &window);
    }
    if let Some(number) = id
        .strip_prefix(menus::FAVORITE)
        .and_then(|n| n.parse::<usize>().ok())
    {
        return pins::open_favorite(state, mt, &window, number.saturating_sub(1));
    }
    let Some(browser) = window.browser() else {
        return;
    };
    if id == menus::MOVE_TAB_UP || id == menus::MOVE_TAB_DOWN {
        let by = if id == menus::MOVE_TAB_UP { -1 } else { 1 };
        if let (Some(tab), Some(place)) = (browser.active_tab(), window.place_of(&browser)) {
            let _ = tabs::move_by(state, mt, &place, &browser, tab, by);
        }
        return;
    }
    if let Some(toward) = toward(id) {
        if let Some(tab) = browser.active_tab()
            && let Err(error) = rows::move_by(state, mt, &browser, tab, toward)
        {
            eprintln!("Wren could not move the tab: {error}");
        }
        return;
    }
    if id == menus::OPEN_AS_TAB {
        return peeks::expand_active(state, &window, &browser);
    }
    if id == menus::CLOSE_PEEK {
        return peeks::close_active(state, &browser);
    }
    if id == menus::OPEN_PEEK_TAB {
        let opened = browser
            .active_tab()
            .ok_or_else(|| "There is no tab.".to_string())
            .and_then(|tab| peeks::open(state, &browser, tab, PEEK_TAB_URL));
        if let Err(error) = opened {
            eprintln!("Wren opened no peek: {error}");
        }
        return;
    }
    let _ = match id {
        menus::COPY_URL => tabs::copy_url(&browser),
        menus::DUPLICATE_TAB => browser
            .active_tab()
            .map_or(Ok(()), |tab| tabs::duplicate(state, tab)),
        menus::SELECT_NEXT_TAB => browser.run_chromium_command(ChromiumCommand::SelectNextTab),
        menus::SELECT_PREVIOUS_TAB => {
            browser.run_chromium_command(ChromiumCommand::SelectPreviousTab)
        }
        _ => Ok(()),
    };
}

// Which way item `id` moves the active tab among a stack's rows, if it does.
fn toward(id: &str) -> Option<Toward> {
    Some(match id {
        menus::MOVE_TAB_LEFT => Toward::Left,
        menus::MOVE_TAB_RIGHT => Toward::Right,
        menus::MOVE_TAB_TO_ROW_ABOVE => Toward::Above,
        menus::MOVE_TAB_TO_ROW_BELOW => Toward::Below,
        _ => return None,
    })
}

// What item `id` does in a window laid out as a stack, if it acts on its canvas:
// Move Tab Up and Down are Row Above and Row Below there, and Select Next and
// Previous Tab stay in the active tab's row.
fn canvas_step(id: &str) -> Option<(CanvasStep, isize)> {
    Some(match id {
        menus::MOVE_TAB_UP => (CanvasStep::Row, -1),
        menus::MOVE_TAB_DOWN => (CanvasStep::Row, 1),
        menus::SELECT_PREVIOUS_TAB => (CanvasStep::Tab, -1),
        menus::SELECT_NEXT_TAB => (CanvasStep::Tab, 1),
        menus::NARROW_PAGE => (CanvasStep::Width, -1),
        menus::WIDEN_PAGE => (CanvasStep::Width, 1),
        _ => return None,
    })
}

// Toggle UI DevTools: closes `page`'s DevTools if they are open, or
// opens them. Each window's page has its own, and a site's DevTools
// stays open.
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

// Reload UI: reloads `page`, not its window's tabs.
fn reload_ui(page: &PageWindow) {
    if let Err(error) = page.web_view.reload() {
        eprintln!("Wren could not reload the UI: {error:?}");
    }
}
