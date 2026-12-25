// The calls a browser window's page makes (`wren.invoke`), each by name, and
// the messages the app sends it (`wren.on`): one file for each kind, paired
// with the file of its name in src/renderer/ipc/, the page's side; the
// onboarding window's (onboarding.rs); the Settings window's (settings.rs);
// and wren://migrate's, which come through Wren Components (migrate.rs).
// Keep the two sides together. A handler reads its call, calls one action of
// a part, and answers. What a window's page has been told is told.rs's, and
// what Chromium's changes tell each page is changes.rs's.

mod ad_block;
mod analytics;
mod anchors;
mod browser;
mod canvas;
pub mod changes;
mod default_browser;
mod downloads;
mod extensions;
mod find;
mod groups;
mod items;
mod media;
mod menu;
mod migrate;
mod omnibox;
mod onboarding;
mod peeks;
mod perf;
mod permission;
mod pins;
mod profile_move;
mod profiles;
mod quit;
mod settings;
mod shortcuts;
mod side_panel;
mod sidebar;
mod site;
mod spaces;
mod splits;
mod tab_switcher;
mod tabs;
mod toast;
mod told;
mod update;
mod window;

use std::rc::{Rc, Weak};

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use wren::{Browser, MainThread, MenuItem, PageCall, WebView};

use crate::app::State;
use crate::menus;
use crate::platform;
use crate::tabs::input::give_keyboard;
use crate::tabs::is_new_tab;
use crate::windows::{self, BrowserWindow, WindowId};

pub use ad_block::broadcast_ad_block;
pub use anchors::send_anchors;
pub use browser::send_status;
pub use canvas::{CanvasStep, send_canvas_step};
pub use default_browser::broadcast_default_browser;
pub use downloads::{
    DownloadsShelf, downloads_changed, send_download_changes, send_downloads, send_indicator,
    send_reveal, show_downloads_bubble,
};
pub use extensions::send_extensions;
pub use find::{send_find, show_find_bar};
pub use media::send_media_changes;
pub use menu::send_toggle_sidebar;
pub use migrate::handle_migrate;
pub use omnibox::{
    OmniboxTarget, focus_location_bar, send_close_omnibox, send_omnibox, send_show_omnibox,
    stop_omnibox,
};
pub use onboarding::handle_onboarding;
pub use peeks::send_expand_peek;
pub use permission::{send_permission, show_permission_prompt};
pub use pins::{broadcast_pin_used, broadcast_pins};
pub use profile_move::{ProfileMove, ask_before_profile_move, forget_move_question};
pub use quit::{OpenQuitPrompt, quit_window_closing, show_quit_prompt};
pub use settings::{broadcast_settings, handle_settings_window, send_quit_warning};
pub use shortcuts::broadcast_shortcuts;
pub use side_panel::send_side_panel;
pub use sidebar::check_sidebar_hover;
pub use site::send_site;
pub use spaces::broadcast_spaces;
pub use tab_switcher::{TabSwitcher, step_tab_switcher, watch_tab_switcher_keys};
pub use tabs::{TabChanges, send_no_tabs_for, send_tabs};
pub use toast::{OwnToast, send_toast, show_requested_toast, show_toast, show_zoom_bubble};
pub use told::Told;
pub use update::{broadcast_update, send_open_update};
pub use window::{
    check_top_bar_hover, send_accent_colour, send_blocked, send_choose_space, send_full_screen,
    send_new_tab_page, show_active, watch_maximize,
};
use window::{send_profile, send_space};

/// The window a page is in, as its handlers find it again: not the window
/// itself, which owns the page and its handlers.
#[derive(Clone)]
pub struct WindowRef {
    state: Weak<State>,
    id: WindowId,
}

impl WindowRef {
    pub fn new(state: &Rc<State>, id: WindowId) -> WindowRef {
        WindowRef {
            state: Rc::downgrade(state),
            id,
        }
    }

    /// The app's state, unless the app is closing.
    fn state(&self) -> Result<Rc<State>, &'static str> {
        self.state.upgrade().ok_or("The app is closing.")
    }
}

pub fn handle_ui(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    window::handle(web_view, window, mt);
    menu::handle(web_view, window, mt);
    analytics::handle(web_view, window);
    sidebar::handle(web_view, window);
    settings::handle(web_view, window, mt);
    shortcuts::handle(web_view, window);
    browser::handle(web_view, window, mt);
    canvas::handle(web_view, window, mt);
    tabs::handle(web_view, window);
    media::handle(web_view, window, mt);
    groups::handle(web_view, window, mt);
    splits::handle(web_view, window, mt);
    side_panel::handle(web_view, window);
    site::handle(web_view, window, mt);
    extensions::handle(web_view, window);
    anchors::handle(web_view, window);
    omnibox::handle(web_view, window, mt);
    find::handle(web_view, window);
    toast::handle(web_view, window);
    permission::handle(web_view, window);
    update::handle(web_view, window);
    quit::handle(web_view, window, mt);
    perf::handle(web_view, window, mt);
    profiles::handle(web_view, window, mt);
    ad_block::handle(web_view, mt);
    default_browser::handle(web_view, mt);
    spaces::handle(web_view, window, mt);
    pins::handle(web_view, window, mt);
    peeks::handle(web_view, window, mt);
    items::handle(web_view, window, mt);
    profile_move::handle(web_view, window);
    tab_switcher::handle(web_view, window);
    downloads::handle(web_view, window, mt);
}

/// Tells the page all it shows of `browser`, as it comes in front, and then
/// that its space is the window's: the page has the new space's tabs as it
/// switches to it.
pub fn send_browser(state: &State, window: &BrowserWindow, browser: &Browser) {
    send_tabs(state, window, browser);
    send_side_panel(state, window, browser);
    send_site(window, browser);
    send_extensions(state, window, browser);
    send_anchors(window, browser);
    send_toast(state, window, browser);
    send_permission(window, browser);
    send_find(window, browser);
    send_downloads(state, window, browser);
    send_indicator(window, browser);
    send_blocked(window);
    send_profile(window);
    send_space(window);
}

/// Tells the page its space has no Browser, or it is on none: no tabs, and
/// nothing of one; then the space, as `send_browser` does.
pub fn send_no_browser(window: &BrowserWindow) {
    tabs::send_no_tabs(window);
    side_panel::send_no_side_panel(window);
    site::send_no_site(window);
    extensions::send_no_extensions(window);
    anchors::send_no_anchors(window);
    toast::send_no_toast(window);
    permission::send_no_permission(window);
    find::send_no_find(window);
    downloads::send_no_indicator(window);
    send_blocked(window);
    send_profile(window);
    send_space(window);
}

// What a call asks, the app's state, and the call to answer. A call that
// asks nothing the app can read, or comes as the app closes, is failed.
fn asked<V: DeserializeOwned>(
    window: &WindowRef,
    call: PageCall,
) -> Option<(V, Rc<State>, PageCall)> {
    let found = call
        .value::<V>()
        .map_err(|error| error.to_string())
        .and_then(|value| Ok((value, window.state()?)));
    match found {
        Ok((value, state)) => Some((value, state, call)),
        Err(error) => {
            let _ = call.fail(&error);
            None
        }
    }
}

/// Where a menu that is for nothing in particular goes: the point in the page.
#[derive(Deserialize)]
struct MenuPoint {
    x: f64,
    y: f64,
}

/// Where a context menu goes: what it is for (a download's ID, or a
/// permission's), and the point in the page.
#[derive(Deserialize)]
struct MenuAt<Id> {
    id: Id,
    x: f64,
    y: f64,
}

// Shows `items` as a context menu at `point` in `window`'s page, and hands
// the ID chosen, if any, to `done`. A Chromium command among them runs on
// `browser`.
fn show_menu(
    state: &State,
    mt: MainThread,
    window: &BrowserWindow,
    point: (f64, f64),
    items: &[MenuItem],
    browser: Option<Browser>,
    done: impl FnOnce(Option<String>) + 'static,
) -> Result<(), String> {
    let style = menus::style(state, windows::menu_look(window));
    let owner = window.page.web_view.view();
    platform::show_context_menu(mt, owner, point, items, browser, style, done)
}

// Answers a call for a context menu: `show` finds what the menu is for and
// shows it with `done`, which answers the call with the item chosen. A menu
// that is not shown drops `done`, and with it the call, which fails it.
fn menu_call<Id: DeserializeOwned>(
    window: &WindowRef,
    call: PageCall,
    show: impl FnOnce(
        &Rc<State>,
        &BrowserWindow,
        &Browser,
        MenuAt<Id>,
        Box<dyn FnOnce(Option<String>)>,
    ) -> Result<(), String>,
) {
    let at = match call.value::<MenuAt<Id>>() {
        Ok(at) => at,
        Err(error) => {
            let _ = call.fail(&error.to_string());
            return;
        }
    };
    let found = with_browser(window, |found, browser| {
        Ok((window.state()?, found.id, browser.clone()))
    });
    let (state, id, browser) = match found {
        Ok(found) => found,
        Err(error) => {
            let _ = call.fail(&error);
            return;
        }
    };
    let Some(found) = state.windows.get(id) else {
        let _ = call.fail("The window is closing.");
        return;
    };
    let done = Box::new(move |chosen: Option<String>| {
        let _ = call.answer(&chosen);
    });
    if let Err(error) = show(&state, &found, &browser, at, done) {
        eprintln!("Wren showed no menu: {error}");
    }
}

// The active tab's page has the keyboard back, as the omnibox or the find
// bar closes. Not a New Tab page's: Chromium would ask for the address field
// for it (`focus_location_bar`, omnibox.rs), and the omnibox that closed
// would open again.
fn give_back_keyboard(state: &State, browser: &Browser) {
    if let Some(tab) = browser.active_tab()
        && !is_new_tab(&tab.url())
    {
        give_keyboard(state, tab);
    }
}

/// Sends `name` to every browser window's page and to the Settings window's,
/// for what both show, such as the settings, the shortcuts and whether Wren
/// is the default browser.
fn broadcast_with_settings_window(state: &State, name: &str, value: &impl Serialize) {
    for window in state.windows.all() {
        let _ = window.page.web_view.send(name, value);
    }
    if let Some(page) = crate::settings::window::current(state) {
        let _ = page.web_view.send(name, value);
    }
}

fn failed(error: wren::Error) -> String {
    format!("{error:?}")
}

// Runs a handler with the page's window, or fails the call once it is gone.
fn with_window<A>(
    window: &WindowRef,
    handler: impl FnOnce(&BrowserWindow) -> Result<A, String>,
) -> Result<A, String> {
    let state = window.state()?;
    let found = state
        .windows
        .get(window.id)
        .ok_or("The window is closing.")?;
    handler(&found)
}

// Runs a handler with the page's window and its Browser in front, or fails
// the call while there is none.
fn with_browser<A>(
    window: &WindowRef,
    handler: impl FnOnce(&BrowserWindow, &Browser) -> Result<A, String>,
) -> Result<A, String> {
    with_window(window, |found| {
        let browser = found.browser().ok_or("The window has no Browser yet.")?;
        handler(found, &browser)
    })
}
