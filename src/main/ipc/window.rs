use std::rc::Rc;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use wren::{MainThread, WebView, WindowState};

use super::contract::{contract, on, send};
use super::page::{PageRef, PageWindowRef};
use super::{WindowRef, with_window};
use crate::app::State;
use crate::db::SpaceId;
use crate::features::tabs::input::{self, InputLock};
use crate::features::windows::{self, BrowserWindow, HoverRegions, MiniWren, Place};
use crate::platform::{self, PageWindow};

contract! {
    /// Shows the window, once the page has drawn what it shows. Until then it
    /// is hidden; later calls do nothing.
    call Show = "appWindow.show" {} -> ();
    /// What makes the window a Mini Wren; null for a browser window. It never
    /// changes.
    call GetMiniWren = "appWindow.miniWren" {} -> Option<MiniWren>;
    /// Moves a Mini Wren's page to a new tab of a window the user browses in,
    /// in `space`, or with none, the space the app picks. A page of its own
    /// profile does not load again; one of another is made again there, once
    /// the user says it may (`profileMove`). That window comes forward, and
    /// the Mini Wren closes. Fails for a window that is no Mini Wren, one on
    /// the New Tab page, or a private page sent to another profile.
    call OpenAsTab = "appWindow.openAsTab" { space: Option<SpaceId> } -> ();
    /// Whether the window is a Mini Wren on the New Tab page, drawn as the
    /// omnibox alone, filling the window. The window has no buttons, and
    /// closes as it goes out of use. False for a browser window.
    call GetNewTabPage = "appWindow.newTabPage" {} -> bool;
    event NewTabPage = "appWindow.newTabPage" (bool);
    /// Closes the window, as its close button does.
    call Close = "appWindow.close" {} -> ();
    /// Minimises the window.
    call Minimize = "appWindow.minimize" {} -> ();
    /// Maximises the window, or restores it if already maximised.
    call Maximize = "appWindow.maximize" {} -> ();
    /// Whether the window is maximised, which on macOS is zoomed.
    call GetMaximized = "appWindow.maximized" {} -> bool;
    event Maximized = "appWindow.maximized" (bool);
    /// Positions Windows' layered HTMAXBUTTON overlay for Snap Layouts, or
    /// hides it for null.
    call SetMaximizeButton = "appWindow.setMaximizeButton" {
        rect: Option<MaximizeButtonRect>
    } -> ();
    /// Whether the pointer is over Windows' layered maximise button overlay.
    call GetMaximizeHovered = "appWindow.maximizeHovered" {} -> bool;
    event MaximizeHovered = "appWindow.maximizeHovered" (bool);
    /// Shows the native Win32 window system menu at client coordinates, in
    /// logical DIPs.
    call ShowSystemMenu = "appWindow.showSystemMenu" { x: f64, y: f64 } -> ();
    /// Where the pointer brings out the top bar that hides by itself, and
    /// keeps it out, as `sidebar.setHoverRegions` does for the sidebar.
    /// Answers whether it is over now; `onTopBarHovered` says when that
    /// changes.
    call SetTopBarRegions = "appWindow.setTopBarRegions" { regions: HoverRegions } -> bool;
    event TopBarHovered = "appWindow.topBarHovered" (bool);
    /// Takes the keyboard from the tab that has it, for a field the user did
    /// not press into.
    call TakeKeyboard = "appWindow.takeKeyboard" {} -> ();
    /// Gives the keyboard back to the active tab's page.
    call GiveBackKeyboard = "appWindow.giveBackKeyboard" {} -> ();
    /// Whether the window is in use: main, or under a sheet or bubble of its
    /// own.
    call GetActive = "appWindow.active" {} -> bool;
    event Active = "appWindow.active" (bool);
    /// Whether one of Chromium's dialogs over the window, such as an
    /// extension's install prompt, blocks it as Chrome blocks its window.
    call GetBlocked = "appWindow.blocked" {} -> bool;
    event Blocked = "appWindow.blocked" (bool);
    /// Holds `lock` on the window's tabs, or lets it go. They ignore input
    /// while any lock is held.
    call LockTabInput = "appWindow.lockTabInput" { lock: InputLock, held: bool } -> ();
    /// Whether the window's space has an active tab, as the app knows it now.
    /// The tabs the page was told can be behind: a window opened for links
    /// shows its Browser with only its placeholder, then opens them.
    call HasActiveTab = "appWindow.hasActiveTab" {} -> bool;
    /// The space the window shows; null while it waits for its first Browser,
    /// or shows a profile.
    call GetSpace = "appWindow.space" {} -> Option<ShownSpace>;
    event SpaceShown = "appWindow.space" (Option<ShownSpace>);
    /// The profile the window shows, which it never switches from; null for a
    /// window of spaces.
    call GetProfile = "appWindow.profile" {} -> Option<ShownProfile>;
    event ProfileShown = "appWindow.profile" (Option<ShownProfile>);
    /// Brings a space forward: its tabs, or the space empty until one is
    /// opened. Fails if the space is gone.
    call ShowSpace = "appWindow.showSpace" { space: SpaceId } -> ();
    /// Puts the window on no space, for the user to make one. Fails for a
    /// window not on a space.
    call StartNewSpace = "appWindow.startNewSpace" {} -> ();
    /// Brings the window back to the space it left to make one, or the one
    /// used last if that is gone.
    call CancelNewSpace = "appWindow.cancelNewSpace" {} -> ();
    /// The user chose a space from the main menu, for the page to bring
    /// forward as a press would.
    event ChooseSpace = "appWindow.chooseSpace" (SpaceId);
    /// Whether the window is full screen, or going to be.
    call GetFullScreen = "appWindow.fullScreen" {} -> bool;
    event FullScreen = "appWindow.fullScreen" (bool);
    /// Draws the window itself dark or light, as the page's colours are: the
    /// blur behind the page, and the window's buttons. What AppKit draws over
    /// the window (menus, sheets) stays as the system is.
    call SetDark = "appWindow.setDark" { dark: bool } -> ();
    /// Whether the system draws a backdrop behind the page, such as macOS's
    /// blur or Windows 11's Mica. Without one, the page draws its own
    /// background. It never changes.
    call GetHasBackdrop = "appWindow.hasBackdrop" {} -> bool;
    /// Puts the close, minimise and zoom buttons with the close button's top
    /// left at `at`, in points, or hides them for null. A no-op on platforms
    /// without movable native window buttons.
    call SetButtons = "appWindow.setButtons" { at: Option<(f64, f64)> } -> ();
    /// The colour the user chose for the system's controls, as #rrggbb.
    call GetAccentColour = "appWindow.accentColour" {} -> String;
    /// The user chose another; only a window whose part watches it hears this
    /// (the Settings window's).
    event AccentColour = "appWindow.accentColour" (String);
}

/// The space the page draws for a window on a profile, made up, as no space
/// of the database has ID 0. Its tabs are this space's.
const PROFILE_SPACE: SpaceId = 0;

/// The profile a window shows, rather than spaces: its ID, or its
/// off-the-record side.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "WindowProfile")]
pub struct ShownProfile {
    id: String,
    off_the_record: bool,
}

/// The space the page draws `place`'s tabs in: a space's own, or a
/// profile's made-up one.
pub(super) fn page_space(place: Option<Place>) -> Option<SpaceId> {
    match place? {
        Place::Space(space) => Some(space),
        Place::Profile { .. } => Some(PROFILE_SPACE),
    }
}

/// The space a window is on, or that it is on none while the user makes one.
/// In one message, so the page never draws a window between the two.
#[derive(Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(rename = "WindowSpace")]
pub enum ShownSpace {
    Space { id: SpaceId },
    NewSpace,
}

/// What the page is told of the window's space: null while it waits for its
/// first Browser, or shows a profile.
fn shown_space(window: &BrowserWindow) -> Option<ShownSpace> {
    match (window.space(), window.left_space()) {
        (Some(id), _) => Some(ShownSpace::Space { id }),
        (None, Some(_)) => Some(ShownSpace::NewSpace),
        (None, None) => None,
    }
}

fn shown_profile(window: &BrowserWindow) -> Option<ShownProfile> {
    match window.place()? {
        Place::Profile { id, off_the_record } => Some(ShownProfile { id, off_the_record }),
        Place::Space(_) => None,
    }
}

/// Where Windows' layered Snap Layouts maximise overlay goes, in the client
/// area's logical DIPs.
#[derive(Deserialize, TS)]
pub struct MaximizeButtonRect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    handle_page(web_view, window, mt);

    on(web_view, window, move |page, to: OpenAsTab| {
        windows::mini_wren::open_as_tab(&page.state()?, mt, page.id, to.space)
    });

    // windows/window/hover.rs follows the pointer.
    on(web_view, window, |page, set: SetTopBarRegions| {
        with_window(page, |window| Ok(window.follow_top_bar_hover(set.regions)))
    });

    on(web_view, window, |page, _: TakeKeyboard| {
        with_window(page, |window| {
            window
                .page
                .web_view
                .focus()
                .map_err(|error| error.to_string())
        })
    });

    on(web_view, window, |page, _: GiveBackKeyboard| {
        with_window(page, |window| {
            let state = page.state()?;
            if let Some(browser) = window.browser() {
                input::give_back_keyboard(&state, &browser);
            }
            Ok(())
        })
    });

    on(web_view, window, |page, _: GetSpace| {
        with_window(page, |window| Ok(shown_space(window)))
    });

    on(web_view, window, |page, _: GetProfile| {
        with_window(page, |window| Ok(shown_profile(window)))
    });

    on(web_view, window, |page, _: GetMiniWren| {
        with_window(page, |window| Ok(window.mini_wren()))
    });

    on(web_view, window, |page, _: GetNewTabPage| {
        with_window(page, |window| Ok(window.is_empty_mini_wren()))
    });

    on(web_view, window, |page, _: GetBlocked| {
        with_window(page, |window| Ok(window.is_blocked()))
    });

    on(web_view, window, move |page, set: LockTabInput| {
        with_window(page, |window| {
            input::set_on_window(&*page.state()?, mt, window, set.lock, set.held);
            Ok(())
        })
    });

    on(web_view, window, |page, _: HasActiveTab| {
        with_window(page, |window| {
            Ok(window.active_tab(&*page.state()?).is_some())
        })
    });

    on(web_view, window, |page, show: ShowSpace| {
        windows::switch_space(&*page.state()?, page.id, show.space)
    });

    on(web_view, window, |page, _: StartNewSpace| {
        windows::new_space(&*page.state()?, page.id)
    });

    on(web_view, window, |page, _: CancelNewSpace| {
        windows::cancel_new_space(&*page.state()?, page.id)
    });
}

/// Registers a page window's calls, and tells its page as the window
/// maximises, goes full screen or comes back.
pub(super) fn handle_page_window(
    window: &Rc<PageWindow>,
    state: &Rc<State>,
    mt: MainThread,
) -> PageWindowRef {
    let page = PageWindowRef::new(state, window);
    handle_page(&window.web_view, &page, mt);
    let weak = page.window.clone();
    watch_maximize(window, move |send| {
        if let Some(window) = weak.upgrade() {
            send(&window);
        }
    });
    let weak = page.window.clone();
    window.watch_full_screen(move |full_screen| {
        if let Some(window) = weak.upgrade() {
            send_full_screen(&window, full_screen);
        }
    });
    page
}

/// Tells a window's page when the window maximises or restores, and when
/// the pointer goes over Windows' maximise button or leaves it. `page`
/// finds the page each time, and passes it to what it is given, while there
/// is one.
pub fn watch_maximize(window: &PageWindow, page: impl Fn(&dyn Fn(&PageWindow)) + Clone + 'static) {
    let maximized_page = page.clone();
    window.watch_maximized(move |maximized| {
        maximized_page(&|page| send_maximized(page, maximized));
    });
    window.windows_watch_maximize_hovered(move |hovered| {
        page(&|page| send_maximize_hovered(page, hovered));
    });
}

/// The calls any page's window answers, of the window alone.
fn handle_page(web_view: &WebView, page: &impl PageRef, mt: MainThread) {
    on(web_view, page, |page, _: Show| page.show());

    on(web_view, page, move |page, _: Close| page.close(mt));

    on(web_view, page, |page, _: Minimize| {
        page.with_page(|page| {
            page.set_state(WindowState::Minimized);
            Ok(())
        })
    });

    on(web_view, page, |page, _: Maximize| {
        page.with_page(|page| {
            page.toggle_maximize();
            Ok(())
        })
    });

    on(web_view, page, |page, _: GetMaximized| {
        page.with_page(|page| Ok(page.is_maximized()))
    });

    on(web_view, page, |page, set: SetMaximizeButton| {
        page.with_page(|page| {
            page.windows_set_maximize_button(set.rect.map(|r| (r.x, r.y, r.width, r.height)));
            Ok(())
        })
    });

    on(web_view, page, |page, _: GetMaximizeHovered| {
        page.with_page(|page| Ok(page.windows_is_maximize_hovered()))
    });

    on(web_view, page, |page, at: ShowSystemMenu| {
        page.with_page(|page| {
            page.windows_show_system_menu((at.x, at.y));
            Ok(())
        })
    });

    on(web_view, page, |page, _: GetActive| {
        page.with_page(|page| Ok(page.is_active()))
    });

    on(web_view, page, |page, _: GetFullScreen| {
        page.with_page(|page| Ok(page.is_full_screen()))
    });

    on(web_view, page, |page, set: SetDark| {
        page.with_page(|page| {
            page.set_dark(set.dark);
            Ok(())
        })
    });

    on(web_view, page, |page, _: GetHasBackdrop| {
        page.with_page(|page| Ok(page.has_backdrop()))
    });

    on(web_view, page, |_, _: GetAccentColour| {
        Ok(platform::accent_colour())
    });

    on(web_view, page, |page, set: SetButtons| {
        page.with_page(|page| {
            if platform::HAS_NATIVE_WINDOW_BUTTONS {
                page.macos_set_buttons(set.at);
            }
            Ok(())
        })
    });
}

/// Tells the page whether its window is active.
pub fn send_active(window: &PageWindow, active: bool) {
    // Fails only while the page is loading; it asks first once it is there.
    send::<Active>(&window.web_view, &active);
}

/// Watches activation for a standalone `PageWindow` (Settings, Onboarding, Visualiser),
/// updating macOS's backdrop state and telling its page.
pub fn watch_page_active(page: &Rc<PageWindow>, mt: MainThread) {
    let weak = Rc::downgrade(page);
    page.watch_active(mt, move |active| {
        if let Some(page) = weak.upgrade() {
            page.macos_set_active(active);
            send_active(&page, active);
        }
    });
}

/// Checks whether the pointer is over the window's top bar, as it moves or
/// the window comes into use or goes out of it, and tells the page if that
/// changed.
pub fn check_top_bar_hover(window: &BrowserWindow) {
    if let Some(over) = window.check_top_bar_hover() {
        send::<TopBarHovered>(&window.page.web_view, &over);
    }
}

/// Tells the page whether one of Chromium's dialogs blocks it, as one opens
/// or closes, or another Browser comes in front.
pub fn send_blocked(window: &BrowserWindow) {
    send::<Blocked>(&window.page.web_view, &window.is_blocked());
}

/// Tells the page whether its Mini Wren is on the New Tab page, drawn as
/// the omnibox alone.
pub fn send_new_tab_page(window: &BrowserWindow) {
    send::<NewTabPage>(&window.page.web_view, &window.is_empty_mini_wren());
}

/// Tells the page which space the window shows.
pub fn send_space(window: &BrowserWindow) {
    send::<SpaceShown>(&window.page.web_view, &shown_space(window));
}

/// Tells the page which profile the window shows, if it shows one.
pub fn send_profile(window: &BrowserWindow) {
    send::<ProfileShown>(&window.page.web_view, &shown_profile(window));
}

/// Tells the page the user chose `space` from the main menu, for it to bring
/// forward as a press in the sidebar does.
pub fn send_choose_space(window: &BrowserWindow, space: SpaceId) {
    send::<ChooseSpace>(&window.page.web_view, &space);
}

/// Tells the page the user chose another accent colour.
pub fn send_accent_colour(window: &PageWindow) {
    send::<AccentColour>(&window.web_view, &platform::accent_colour());
}

/// Tells the page the window is going full screen, or coming back.
pub fn send_full_screen(window: &PageWindow, full_screen: bool) {
    send::<FullScreen>(&window.web_view, &full_screen);
}

/// Tells the page whether the window is maximised.
fn send_maximized(window: &PageWindow, maximized: bool) {
    send::<Maximized>(&window.web_view, &maximized);
}

/// Tells the page whether the pointer is over Windows' layered maximise button overlay.
fn send_maximize_hovered(window: &PageWindow, hovered: bool) {
    send::<MaximizeHovered>(&window.web_view, &hovered);
}
