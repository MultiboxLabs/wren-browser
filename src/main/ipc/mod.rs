// The calls a browser window's page makes, and the messages the app sends it:
// one file for each kind, which declares both sides of its own
// (`contract!`, contract.rs); the onboarding window's (onboarding.rs); the
// Settings window's (settings.rs); the Browser Visualiser's
// (visualiser.rs); and wren://migrate's, which come through
// Wren Components (migrate.rs). A handler reads its call, calls one action of
// a part, and answers. What a window's page has been told is told.rs's.

mod ad_block;
mod analytics;
mod anchors;
mod browser;
mod canvas;
mod contract;
mod default_browser;
mod downloads;
mod extensions;
mod find;
mod groups;
mod items;
mod library;
mod media;
mod menu;
mod migrate;
mod omnibox;
mod onboarding;
mod page;
mod peeks;
mod perf;
mod permission;
mod pins;
mod profile_move;
mod profiles;
mod quit;
mod recovery;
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
mod visualiser;
mod window;

use wren::{Browser, MainThread, MenuItem, WebView};

use crate::app::State;
use crate::features::windows::{self, BrowserWindow};
use crate::menus;
use crate::platform;

pub use ad_block::broadcast_ad_block;
pub use anchors::send_anchors;
pub use browser::send_status;
pub use canvas::{CanvasStep, send_canvas_step};
use contract::{WebViewEvent, send};
pub use default_browser::broadcast_default_browser;
pub use downloads::{send_download_changes, send_downloads, send_indicator, send_show_shelf};
pub use extensions::send_extensions;
pub use find::{send_find, send_show_find};
pub use library::{LibraryReveal, send_library_reveal};
pub use media::send_media_changes;
pub use menu::send_toggle_sidebar;
pub use migrate::{handle_migrate, send_migrate_progress, send_migrate_progress_in};
pub use omnibox::{send_close_omnibox, send_omnibox, send_show_omnibox};
pub use onboarding::handle_onboarding;
pub use page::WindowRef;
use page::{with_browser, with_window};
pub use peeks::send_expand_peek;
pub use permission::send_permission;
pub use pins::{broadcast_pin_look, broadcast_pin_used, broadcast_pins};
pub use profile_move::send_profile_move_question;
pub use quit::{send_hide_quit, send_show_quit};
pub use recovery::broadcast_recovery_notice;
pub use settings::{broadcast_settings, handle_settings_window, send_quit_warning};
pub use shortcuts::broadcast_shortcuts;
pub use side_panel::send_side_panel;
pub use sidebar::check_sidebar_hover;
pub use site::send_site;
pub use spaces::broadcast_spaces;
pub use tab_switcher::{
    send_tab_switcher_cancel, send_tab_switcher_release, send_tab_switcher_step,
};
pub use tabs::{TabChanges, send_no_tabs_for, send_tabs};
pub use toast::send_toast;
pub use told::{Told, forget_changed, has_new_tab};
pub use update::{broadcast_update, send_open_update};
pub use visualiser::handle_visualiser;
pub use window::{
    check_top_bar_hover, send_accent_colour, send_active, send_blocked, send_choose_space,
    send_full_screen, send_new_tab_page, watch_maximize, watch_page_active,
};
use window::{send_profile, send_space};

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
    update::handle(web_view, window, mt);
    quit::handle(web_view, window, mt);
    recovery::handle(web_view, window);
    perf::handle(web_view, window, mt);
    profiles::handle(web_view, window, mt);
    ad_block::handle(web_view, mt);
    default_browser::handle(web_view, window, mt);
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
    platform::show_context_menu(mt, owner, point, items, browser, style, done).inspect_err(
        |error| {
            eprintln!("Wren could not show a menu: {error}");
        },
    )
}

// Sends a message to every browser window's page.
fn broadcast<E: WebViewEvent>(state: &State, value: &E::Value) {
    for window in state.windows.all() {
        send::<E>(&window.page.web_view, value);
    }
}

// `broadcast`, and to the Settings window's page, for what both show, such as
// the settings, the shortcuts and whether Wren is the default browser.
fn broadcast_with_settings_window<E: WebViewEvent>(state: &State, value: &E::Value) {
    broadcast::<E>(state, value);
    if let Some(page) = crate::features::settings::window::current(state) {
        send::<E>(&page.web_view, value);
    }
}
