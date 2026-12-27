// Wren Runtime's callbacks. Each finds the part an event is for and calls
// it, and decides nothing itself. What runs once Chromium's call is over
// (`MainThread::later`) is the part's to put off, as the call allows no
// change to a Browser, a tab or a popover.

use std::rc::Rc;

use wren::{
    App, Browser, BrowserType, Change, ChangeKind, ContextMenuRequest, MainThread,
    NavigationAnswer, NavigationRequest, OpenTabAnswer, OpenTabRequest, OpenURLsRequest,
    PopoverAnswer, PopoverKind, PopoverRequest, ProfileExtensionsRequest, QuitPrompt,
    ShortcutAnswer, ShortcutEvent, WindowRequest,
};

use super::{State, commands};
use crate::extensions::{self, components};
use crate::import;
use crate::ipc;
use crate::menus;
use crate::omnibox;
use crate::onboarding;
use crate::pages::SCHEME;
use crate::peeks;
use crate::platform::{self, MenuLook};
use crate::profiles::{self, filling};
use crate::quit_warning;
use crate::settings;
use crate::sidebar::items;
use crate::tab_switcher;
use crate::tabs;
use crate::windows;

pub struct Wren {
    pub state: Rc<State>,
}

impl App for Wren {
    fn ready(&self, mt: MainThread) {
        menus::update_main_menu(&self.state, mt);
        settings::check_default_browser(&self.state, mt);
        components::ready(&self.state, mt);
        ipc::handle_migrate(mt, &self.state);
        tab_switcher::watch_keys(&self.state);
        let pages = self.state.pages.clone();
        let _ = mt.set_scheme_handler(SCHEME, Some(Box::new(move |request| pages.serve(request))));
        // The pages get a Profile of their own, so their storage is not
        // among the user's sites'.
        let state = self.state.clone();
        mt.create_ephemeral_profile(move |result| match result {
            Ok(profile) => {
                *state.ui_profile.borrow_mut() = Some(profile);
                state.start(mt);
            }
            Err(_) => mt.quit(),
        });
    }

    // Which of the app's extensions a profile gets (extensions/mod.rs).
    fn profile_extensions(&self, request: &mut ProfileExtensionsRequest) {
        extensions::for_profile(&self.state, request);
    }

    // Required: Chromium opened a Browser of its own. A normal one, a
    // restored window or one a link or the omnibox asked for, is shown in a
    // window of its own, on the space it came from, or an incognito one on
    // its profile's off-the-record side (`place_opened`). DevTools gets a
    // plain window of its own (windows/devtools.rs), and the rest (a popup,
    // an app's window) a Mini Wren (`open_popup`).
    fn browser_opened(
        &self,
        mt: MainThread,
        opened: Browser,
        kind: BrowserType,
        opener: Option<Browser>,
    ) {
        match kind {
            BrowserType::Normal => windows::place_opened(&self.state, mt, opened, opener),
            BrowserType::Devtools => self.state.devtools.opened(opened),
            _ => windows::mini_wren::open_popup(&self.state, mt, opened, opener),
        }
    }

    fn changed(&self, mt: MainThread, changes: &[Change]) {
        let state = &self.state;
        if changes
            .iter()
            .any(|change| change.kind == ChangeKind::Profiles)
        {
            profiles::list_changed(state, mt);
        }
        // Keep the menu and General in sync when the warning changes.
        if platform::HAS_QUIT_WARNING
            && changes
                .iter()
                .any(|change| change.kind == ChangeKind::QuitWarning)
        {
            menus::update_main_menu(state, mt);
            ipc::send_quit_warning(state, mt);
        }
        // Here, in System Settings, or on Chromium's settings page.
        if changes
            .iter()
            .any(|change| change.kind == ChangeKind::DefaultBrowser)
        {
            settings::check_default_browser(state, mt);
        }
        // Before anything below tells a page of its tabs.
        for window in state.windows.all() {
            windows::forget_changed(&window, changes);
        }
        for change in changes {
            if change.kind == ChangeKind::ContextMenu
                && let Some(menu) = change.context_menu
            {
                platform::page_menu_changed(menu);
            }
            tabs::record_crash(state, change);
            if let Some(profile) = &change.profile {
                match change.kind {
                    ChangeKind::ProfileOpened => profiles::opened(state, profile),
                    ChangeKind::ProfileClosed => filling::closed(state, &profile.id()),
                    ChangeKind::Autofill => filling::autofill_changed(state, mt, profile),
                    _ => {}
                }
            }
            // Its ad blocker may have been turned on or off, and an extension
            // brought over may now take its pin.
            if change.kind == ChangeKind::Extensions
                && let Some(profile) = &change.profile
            {
                ipc::broadcast_ad_block(state, profile);
                import::pin_waiting_extensions(state, profile);
            }
            let Some(browser) = &change.browser else {
                continue;
            };
            match change.kind {
                ChangeKind::ForegroundRequest => windows::foreground_requested(state, browser),
                // Undocked DevTools shows its active tab.
                ChangeKind::Tabs | ChangeKind::Tab | ChangeKind::Split => {
                    tabs::changed(state, browser, change);
                    state.devtools.tabs_changed(browser);
                }
                _ => {}
            }
        }
        for window in self.state.windows.all() {
            if windows::tell_changes(state, &window, changes) {
                windows::update_title(state, &window);
            }
            // A Mini Wren's page may have gone to the New Tab page, or left
            // it.
            windows::mini_wren::follow_new_tab_page(state, mt, &window);
        }
        // A dialog opened or closed, another Browser came in front, as a
        // switch makes one active and another not, or a Browser's tabs
        // changed, which can make a peek active, or make it a peek no
        // longer.
        if changes.iter().any(|change| {
            matches!(
                change.kind,
                ChangeKind::ModalDialog | ChangeKind::Active | ChangeKind::Tabs | ChangeKind::Tab
            )
        }) {
            menus::update_front_menu(state, mt);
        }
    }

    // A main menu command (commands.rs). On a cold launch from the Windows
    // taskbar Jump List, Wren Runtime can deliver a command right after
    // `ready` before the async `ui_profile` finishes loading; buffer it until
    // `State::start` finishes opening the startup profile.
    fn menu_command(&self, mt: MainThread, id: &str, browser: Option<Browser>) {
        if self.state.ui_profile.borrow().is_none() {
            self.state
                .pending_menu_commands
                .borrow_mut()
                .push(id.to_owned());
            return;
        }
        commands::menu_command(&self.state, mt, id, browser);
    }

    // A key of the shortcut list's (commands.rs).
    fn shortcut(&self, mt: MainThread, event: &ShortcutEvent) -> ShortcutAnswer {
        commands::shortcut(&self.state, mt, event)
    }

    // Toasts and the find bar are the page's: the toast at the window's top
    // right, Chromium's and the app's own alike (ipc/toast.rs), and the bar
    // at the active tab's (ipc/find.rs). The zoom is a toast of the app's
    // instead. A page's request for permissions is the page's too, a prompt
    // off its page info button (ipc/permission.rs), and the download bubble
    // is its shelf or Library (ipc/downloads.rs). The rest of Chromium's
    // popovers are its own still.
    fn popover(&self, mt: MainThread, request: &PopoverRequest) -> PopoverAnswer {
        let state = &self.state;
        match request.kind {
            PopoverKind::Zoom => ipc::show_zoom_bubble(mt, request),
            PopoverKind::Downloads => ipc::show_downloads_bubble(state, mt, request),
            PopoverKind::Permission => ipc::show_permission_prompt(state, mt, request),
            PopoverKind::Toast => ipc::show_requested_toast(state, mt, request),
            PopoverKind::Find => ipc::show_find_bar(state, mt, request),
            _ => PopoverAnswer::Chromium,
        }
    }

    // A pin's tab watches its navigations, and one that leaves for another
    // origin opens in a peek (peeks/navigation.rs).
    fn navigation(&self, _: MainThread, request: &NavigationRequest) -> NavigationAnswer {
        peeks::answer_navigation(&self.state, request)
    }

    // A link Shift-clicked in a tab's page opens in a peek in front of it,
    // not a window (peeks/shift_click.rs).
    fn open_tab(&self, _: MainThread, request: &OpenTabRequest) -> OpenTabAnswer {
        peeks::answer_open_tab(&self.state, request)
    }

    // A page's context menu (menus/page.rs): a link's replaces Open Link as
    // with Open Link in Mini Wren, and every other stays Chromium's.
    fn context_menu(&self, mt: MainThread, request: &ContextMenuRequest) -> PopoverAnswer {
        let state = self.state.clone();
        let (owner, look) = windows::page_menu_owner(&state, request).unzip();
        let style = menus::style(&state, look.unwrap_or(MenuLook::System));
        let link = request.link_url.clone();
        let browser = request.browser.clone();
        platform::show_page_menu(
            mt,
            request,
            owner,
            style,
            menus::page::page_menu,
            move |chosen| {
                if chosen == menus::page::OPEN_LINK_IN_MINI_WREN
                    && let Some(link) = link
                {
                    windows::mini_wren::open_link(&state, mt, link, browser);
                }
            },
        )
    }

    // Chromium wants the address field, as a New Tab page given the
    // keyboard does (omnibox.rs).
    fn focus_location_bar(&self, _: MainThread, browser: Browser) {
        omnibox::focus_location_bar(&self.state, &browser);
    }

    // A page wants the whole window, or is done with it (windows/request.rs).
    fn fullscreen(&self, mt: MainThread, browser: Browser, fullscreen: bool) -> bool {
        windows::fullscreen(&self.state, mt, &browser, fullscreen)
    }

    // Chromium asks for a Browser's window to move, resize, minimise, zoom
    // or come back to normal (windows/request.rs).
    fn window_request(&self, _: MainThread, browser: Browser, request: WindowRequest) {
        windows::answer_request(&self.state, &browser, request);
    }

    // ⌘Q warns in the page of the window used last, in place of Chromium's
    // "Hold ⌘Q to Quit".
    fn quit_prompt(&self, mt: MainThread, prompt: &QuitPrompt) -> PopoverAnswer {
        quit_warning::ask(&self.state, mt, prompt)
    }

    // The quit can no longer be cancelled: every window goes off the screen
    // now, before Chromium closes its Browsers, which would empty it one
    // space at a time. Each is still kept, to come back at the next launch.
    // A relaunch with an update ready installs it first (updates.rs).
    fn quit_committed(&self, mt: MainThread) {
        for window in self.state.windows.all() {
            window.page.hide();
        }
        if let Some(page) = settings::window::current(&self.state) {
            page.hide();
        }
        self.state.updates.quit_committed(mt);
    }

    // Chromium's Settings, About among its pages, as it opens.
    fn update_check(&self, _: MainThread) {
        self.state.updates.about_asked();
    }

    // Each window open now comes back where it is.
    fn will_quit(&self, _: MainThread) {
        for window in self.state.windows.all() {
            windows::save_frame(&self.state, &window);
        }
        self.state.analytics.quit();
    }

    // The Dock icon, with no window open: a new one; or onboarding, until
    // the user is through it.
    fn reopen(&self, mt: MainThread, _: bool) {
        if let Some(onboarding) = onboarding::window(&self.state) {
            return onboarding.bring_forward();
        }
        if self.state.windows.len() == 0 {
            windows::open_recent(&self.state, mt);
        }
    }

    // A link clicked in another app while Wren is the default browser, or a
    // page opened with it: a Mini Wren each (windows/open_urls.rs).
    fn open_urls(&self, mt: MainThread, request: &OpenURLsRequest) {
        windows::open_urls(&self.state, mt, request);
    }

    // A Browser closed: its tabs are forgotten, and its window, of undocked
    // DevTools or the app's own, does what it does as one goes
    // (windows/close.rs).
    fn browser_closed(&self, mt: MainThread, browser: Browser) {
        tabs::roles::forget_closed(&self.state);
        items::carry::forget_gone(&self.state);
        tabs::closes::forget_gone(&self.state);
        tabs::previews::forget(&self.state, &browser);
        if self.state.devtools.closed(&browser) {
            return;
        }
        windows::browser_closed(&self.state, mt, &browser);
    }
}
