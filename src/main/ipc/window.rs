use std::rc::{Rc, Weak};

use serde::{Deserialize, Serialize};
use wren::{MainThread, WebView, WindowState};

use super::{WindowRef, failed, give_back_keyboard, with_window};
use crate::app::State;
use crate::db::SpaceId;
use crate::platform::{self, PageWindow};
use crate::tabs::input::{self, InputLock};
use crate::windows::{self, BrowserWindow, HoverRegions, Place};

/// The space the page draws for a window on a profile, made up, as no space
/// of the database has ID 0. Its tabs are this space's.
const PROFILE_SPACE: SpaceId = 0;

/// The profile a window shows, if it shows one rather than spaces.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ShownProfile {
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

/// The space a window is on, or none while the user makes one. In one
/// message, so the page never draws a window between the two.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum ShownSpace {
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

/// What `window.lockTabInput` takes.
#[derive(Deserialize)]
struct LockTabInput {
    lock: InputLock,
    held: bool,
}

/// What `window.setMaximizeButton` takes (client logical DIPs).
#[derive(Deserialize)]
struct MaximizeButtonRect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

/// What `window.showSystemMenu` takes (client logical DIPs).
#[derive(Deserialize)]
struct WindowPoint {
    x: f64,
    y: f64,
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    handle_page(web_view, window, mt);

    // A Mini Wren's page moves to a tab of a tabbed window, which comes
    // forward, and the Mini Wren closes: in the space the user chose, or
    // with none, the one the app picks.
    let weak = window.clone();
    let _ = web_view.handle("window.openAsTab", move |space: Option<SpaceId>| {
        windows::mini_wren::open_as_tab(&weak.state()?, mt, weak.id, space)
    });

    // Where the pointer brings out the top bar that hides by itself, and
    // keeps it out (windows/window/hover.rs). Answers whether the pointer is
    // over now; "window.topBarHovered" says when that changes.
    let weak = window.clone();
    let _ = web_view.handle("window.setTopBarRegions", move |regions: HoverRegions| {
        with_window(&weak, |window| {
            let hover = &window.top_bar_hover;
            hover.set_regions(regions);
            hover.check(&window.page);
            Ok(hover.is_over())
        })
    });

    // The page takes the keyboard from the tab that has it, for a field of
    // its own the user did not press into (a hover's).
    let weak = window.clone();
    let _ = web_view.handle("window.takeKeyboard", move |()| {
        with_window(&weak, |window| window.page.web_view.focus().map_err(failed))
    });

    // The page gives the keyboard back to the active tab's page.
    let weak = window.clone();
    let _ = web_view.handle("window.giveBackKeyboard", move |()| {
        with_window(&weak, |window| {
            let state = weak.state()?;
            if let Some(browser) = window.browser() {
                give_back_keyboard(&state, &browser);
            }
            Ok(())
        })
    });

    // The space the window shows, or that it is on none while the user
    // makes one; null while it waits for its first Browser, or shows a
    // profile. "window.space" says when it changes.
    let weak = window.clone();
    let _ = web_view.handle("window.space", move |()| {
        with_window(&weak, |window| Ok(shown_space(window)))
    });

    // The profile the window shows, or null for one that shows spaces;
    // "window.profile" says when it is known.
    let weak = window.clone();
    let _ = web_view.handle("window.profile", move |()| {
        with_window(&weak, |window| Ok(shown_profile(window)))
    });

    // What makes the window a Mini Wren, which the page draws with a toolbar
    // and no sidebar; null for a browser window. It never changes.
    let weak = window.clone();
    let _ = web_view.handle("window.miniWren", move |()| {
        with_window(&weak, |window| Ok(window.mini_wren()))
    });

    // Whether the window is a Mini Wren on the New Tab page, drawn as the
    // omnibox alone; "window.newTabPage" says when it changes.
    let weak = window.clone();
    let _ = web_view.handle("window.newTabPage", move |()| {
        with_window(&weak, |window| Ok(window.is_on_new_tab_page()))
    });

    // Whether one of Chromium's dialogs over the window blocks its page, as
    // Chrome's block its window; "window.blocked" says when it changes.
    let weak = window.clone();
    let _ = web_view.handle("window.blocked", move |()| {
        with_window(&weak, |window| Ok(window.is_blocked()))
    });

    // Holds a lock on the window's tabs' input while Wren's own UI covers
    // them, or lets it go.
    let weak = window.clone();
    let _ = web_view.handle("window.lockTabInput", move |call: LockTabInput| {
        with_window(&weak, |window| {
            let state = weak.state()?;
            input::set_on_window(&state, window, call.lock, call.held);
            Ok(())
        })
    });

    // Whether the place in front has an active tab, as the app knows it now.
    // The page opens the omnibox for a new tab in a window that opens with
    // none. The tabs it was told can be behind: a window opened for links
    // shows its Browser with only its placeholder, then opens them.
    let weak = window.clone();
    let _ = web_view.handle("window.hasActiveTab", move |()| {
        with_window(&weak, |window| {
            let state = weak.state()?;
            Ok(window.active_tab(&state).is_some())
        })
    });

    // Brings a space forward in the window; "window.space" follows.
    let weak = window.clone();
    let _ = web_view.handle("window.showSpace", move |space: SpaceId| {
        let state = weak.state()?;
        windows::switch_space(&state, weak.id, space)
    });

    // Puts the window on no space, for the user to make one; "window.space"
    // follows.
    let weak = window.clone();
    let _ = web_view.handle("window.startNewSpace", move |()| {
        let state = weak.state()?;
        windows::new_space(&state, weak.id)
    });

    // Brings the window back to the space it left to make one.
    let weak = window.clone();
    let _ = web_view.handle("window.cancelNewSpace", move |()| {
        let state = weak.state()?;
        windows::cancel_new_space(&state, weak.id)
    });
}

/// How a page's handlers find its window again, which they cannot own: a
/// browser window's, the onboarding's or the Settings window's.
pub trait PageRef: Clone + 'static {
    /// The app, or why it is gone.
    fn app(&self) -> Result<Rc<State>, String>;

    /// Runs `run` with the page's window, or fails once it is gone.
    fn with_page<A>(&self, run: impl FnOnce(&PageWindow) -> Result<A, String>)
    -> Result<A, String>;

    /// Shows the window, once its page has drawn what it shows.
    fn show(&self) -> Result<(), String> {
        self.with_page(|page| {
            page.show();
            Ok(())
        })
    }

    /// Closes the window, as its close button does.
    fn close(&self, _mt: MainThread) -> Result<(), String> {
        self.with_page(|page| {
            page.request_close();
            Ok(())
        })
    }
}

impl PageRef for WindowRef {
    fn app(&self) -> Result<Rc<State>, String> {
        Ok(self.state()?)
    }

    fn with_page<A>(
        &self,
        run: impl FnOnce(&PageWindow) -> Result<A, String>,
    ) -> Result<A, String> {
        with_window(self, |window| run(&window.page))
    }

    // A browser window minimises, if it was asked to, once shown.
    fn show(&self) -> Result<(), String> {
        with_window(self, |window| {
            window.show();
            Ok(())
        })
    }

    fn close(&self, mt: MainThread) -> Result<(), String> {
        windows::close(&self.state()?, mt, self.id);
        Ok(())
    }
}

// Onboarding and Settings each own a page window directly. A handler
// belongs to the window that registered it, even if another opens later.
#[derive(Clone)]
pub(super) struct PageWindowRef {
    state: Weak<State>,
    window: Weak<PageWindow>,
}

impl PageRef for PageWindowRef {
    fn app(&self) -> Result<Rc<State>, String> {
        self.state.upgrade().ok_or("The app is closing.".into())
    }

    fn with_page<A>(
        &self,
        run: impl FnOnce(&PageWindow) -> Result<A, String>,
    ) -> Result<A, String> {
        let window = self.window.upgrade().ok_or("The window is closing.")?;
        run(&window)
    }
}

/// Registers a page window's calls and tells its page when it becomes active.
pub(super) fn handle_page_window(
    window: &Rc<PageWindow>,
    state: &Rc<State>,
    mt: MainThread,
) -> PageWindowRef {
    let page = PageWindowRef {
        state: Rc::downgrade(state),
        window: Rc::downgrade(window),
    };
    handle_page(&window.web_view, &page, mt);
    let weak = page.window.clone();
    window.watch_active(mt, move |active| {
        if let Some(window) = weak.upgrade() {
            show_active(&window, active);
        }
    });
    let weak = page.window.clone();
    watch_maximize(window, move |send| {
        if let Some(window) = weak.upgrade() {
            send(&window);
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
    // The page has drawn what it shows: the window is shown, the first time,
    // and the first of the app's says how long it took to open.
    let weak = page.clone();
    let _ = web_view.handle("window.show", move |()| {
        weak.show()?;
        weak.app()?.analytics.window_shown();
        Ok::<(), String>(())
    });

    // Closes the window, as its close button does.
    let weak = page.clone();
    let _ = web_view.handle("window.close", move |()| weak.close(mt));

    // Minimises the window.
    let weak = page.clone();
    let _ = web_view.handle("window.minimize", move |()| {
        weak.with_page(|page| {
            page.set_state(WindowState::Minimized);
            Ok(())
        })
    });

    // Maximises the window, or restores it if already maximised.
    let weak = page.clone();
    let _ = web_view.handle("window.maximize", move |()| {
        weak.with_page(|page| {
            let next = if page.is_maximized() {
                WindowState::Normal
            } else {
                WindowState::Zoomed
            };
            page.set_state(next);
            Ok(())
        })
    });

    // Whether the window is maximised; "window.maximized" says when it changes.
    let weak = page.clone();
    let _ = web_view.handle("window.maximized", move |()| {
        weak.with_page(|page| Ok(page.is_maximized()))
    });

    // Positions Windows' layered HTMAXBUTTON overlay for Snap Layouts.
    let weak = page.clone();
    let _ = web_view.handle(
        "window.setMaximizeButton",
        move |rect: Option<MaximizeButtonRect>| {
            weak.with_page(|page| {
                page.windows_set_maximize_button(rect.map(|r| (r.x, r.y, r.width, r.height)));
                Ok(())
            })
        },
    );

    // Whether the pointer is over Windows' layered maximise button overlay;
    // "window.maximizeHovered" says when it changes.
    let weak = page.clone();
    let _ = web_view.handle("window.maximizeHovered", move |()| {
        weak.with_page(|page| Ok(page.windows_is_maximize_hovered()))
    });

    // Shows the native Win32 window system menu at client coordinates.
    let weak = page.clone();
    let _ = web_view.handle("window.showSystemMenu", move |at: WindowPoint| {
        weak.with_page(|page| {
            page.windows_show_system_menu((at.x, at.y));
            Ok(())
        })
    });

    // Whether the window is in use; "window.active" says when it changes.
    let weak = page.clone();
    let _ = web_view.handle("window.active", move |()| {
        weak.with_page(|page| Ok(page.is_active()))
    });

    // Whether the window is full screen; "window.fullScreen" says when it
    // starts to go or to come back.
    let weak = page.clone();
    let _ = web_view.handle("window.fullScreen", move |()| {
        weak.with_page(|page| Ok(page.is_full_screen()))
    });

    let weak = page.clone();
    let _ = web_view.handle("window.setDark", move |dark: bool| {
        weak.with_page(|page| {
            page.set_dark(dark);
            Ok(())
        })
    });

    // The colour the user chose for the system's controls, as #rrggbb;
    // "window.accentColour" says when it changes, where the window's part
    // watches it.
    let _ = web_view.handle("window.accentColour", move |()| {
        Ok::<_, String>(platform::accent_colour())
    });

    // Where the window's buttons are, or null while they are hidden.
    // A no-op on platforms without movable native window buttons.
    let weak = page.clone();
    let _ = web_view.handle("window.setButtons", move |at: Option<(f64, f64)>| {
        weak.with_page(|page| {
            if platform::HAS_NATIVE_WINDOW_BUTTONS {
                page.macos_set_buttons(at);
            }
            Ok(())
        })
    });
}

/// The window became active or inactive: it and its page are drawn so.
pub fn show_active(window: &PageWindow, active: bool) {
    window.set_active(active);
    // Fails only while the page is loading; it asks first once it is there.
    let _ = window.web_view.send("window.active", &active);
}

/// Checks whether the pointer is over the window's top bar, as it moves or
/// the window comes into use or goes out of it, and tells the page if that
/// changed.
pub fn check_top_bar_hover(window: &BrowserWindow) {
    if let Some(over) = window.top_bar_hover.check(&window.page) {
        let _ = window.page.web_view.send("window.topBarHovered", &over);
    }
}

/// Tells the page whether one of Chromium's dialogs blocks it, as one opens
/// or closes, or another Browser comes in front.
pub fn send_blocked(window: &BrowserWindow) {
    let _ = window
        .page
        .web_view
        .send("window.blocked", &window.is_blocked());
}

/// Tells the page whether its Mini Wren is on the New Tab page, drawn as
/// the omnibox alone.
pub fn send_new_tab_page(window: &BrowserWindow) {
    let _ = window
        .page
        .web_view
        .send("window.newTabPage", &window.is_on_new_tab_page());
}

/// Tells the page which space the window shows.
pub fn send_space(window: &BrowserWindow) {
    let _ = window
        .page
        .web_view
        .send("window.space", &shown_space(window));
}

/// Tells the page which profile the window shows, if it shows one.
pub fn send_profile(window: &BrowserWindow) {
    let _ = window
        .page
        .web_view
        .send("window.profile", &shown_profile(window));
}

/// Tells the page the user chose `space` from the main menu, for it to bring
/// forward as a press in the sidebar does.
pub fn send_choose_space(window: &BrowserWindow, space: SpaceId) {
    let _ = window.page.web_view.send("window.chooseSpace", &space);
}

/// Tells the page the user chose another accent colour.
pub fn send_accent_colour(window: &PageWindow) {
    let _ = window
        .web_view
        .send("window.accentColour", &platform::accent_colour());
}

/// Tells the page the window is going full screen, or coming back.
pub fn send_full_screen(window: &PageWindow, full_screen: bool) {
    let _ = window.web_view.send("window.fullScreen", &full_screen);
}

/// Tells the page whether the window is maximised.
fn send_maximized(window: &PageWindow, maximized: bool) {
    let _ = window.web_view.send("window.maximized", &maximized);
}

/// Tells the page whether the pointer is over Windows' layered maximise button overlay.
fn send_maximize_hovered(window: &PageWindow, hovered: bool) {
    let _ = window.web_view.send("window.maximizeHovered", &hovered);
}
