// The app's own windows: a window showing one page in a web view (a browser
// window, or a Mini Wren), and the window of Chromium's undocked DevTools.
// What a browser window holds, and what the app does with its windows, is
// windows/'s.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::{Duration, Instant};

use wren::{Browser, MainThread, RequestedBounds, TabCrash, WebView, WindowState};

use super::current;

/// How large a window is, in logical points/DIPs, and whether the user can
/// change it.
#[derive(Clone, Copy, Debug)]
pub enum WindowSize {
    /// Its content starts at `size`, and the user can make it no smaller
    /// than `min`; or larger, and take it full screen. With `fixed_width`,
    /// as macOS's settings windows are, its width stays `size`'s and the
    /// user changes only its height, down to `min`'s.
    Resizable {
        size: (f64, f64),
        min: (f64, f64),
        fixed_width: bool,
    },
    /// Its content is this always, as a setup assistant's is: no resizing,
    /// no zoom and no full screen.
    Fixed((f64, f64)),
}

/// Whether closing the last window quits the app, as the platform's apps
/// do; or it keeps running with none, until the user quits it.
pub const QUITS_WITH_LAST_WINDOW: bool = current::window::QUITS_WITH_LAST_WINDOW;

/// Whether the platform draws movable native window buttons inside the
/// content area that the page positions with `PageWindow::macos_set_buttons`.
pub const HAS_NATIVE_WINDOW_BUTTONS: bool = current::window::HAS_NATIVE_WINDOW_BUTTONS;

/// The Settings window's size, as the platform's settings windows are.
pub const SETTINGS_WINDOW_SIZE: WindowSize = current::window::SETTINGS_WINDOW_SIZE;

/// What shows through the page where it draws nothing: the desktop and the
/// windows behind, blurred. Each platform picks its own material for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backdrop {
    /// A window's own, frosted so that little shows through, for a page that
    /// draws a space's theme over it.
    Window,
    /// A window's own, for a page that draws no theme over it, as a Mini
    /// Wren's toolbar doesn't: no stronger than a themed window looks.
    Bare,
    /// A floating panel's, clearer, so more of what is behind shows: for a
    /// window that is one panel, as a Mini Wren on the New Tab page is.
    Panel,
    /// A sidebar's, as clear as a panel's but lighter: for a window drawn
    /// on it from edge to edge, as the Settings window is.
    Sidebar,
}

/// Whether a window brings the app forward as it takes the keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowKind {
    /// A window: showing it, bringing it forward or clicking it brings the
    /// app forward too.
    Window,
    /// A panel: it takes the keyboard and comes in front of other apps'
    /// windows with the app left in the background, and the app's other
    /// windows where they are, as a window a key opens from any app does.
    /// Clicking it does not bring the app forward either.
    Panel,
}

/// A window's normal frame in the platform's screen coordinates (AppKit points
/// on macOS, physical virtual-screen pixels on Windows) and whether it was
/// maximised, to keep and restore across launches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SavedFrame {
    pub bounds: RequestedBounds,
    pub maximized: bool,
}

/// A popup's content size before any toolbar chrome the page draws above it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PopupContent {
    /// Logical points/DIPs (such as a saved Mini Wren size or default).
    Logical((f64, f64)),
    /// Screen bounds requested by Chromium (`Browser::requested_bounds`), in
    /// platform screen coordinates (AppKit points on macOS, physical virtual-
    /// screen pixels on Windows).
    Requested(RequestedBounds),
}

/// Where a window is on the screens, in the system's own units, from the top
/// left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct WindowBounds {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

type WatchList = Rc<RefCell<Vec<Rc<dyn Fn()>>>>;

/// Limits automatic reloads after a page crashes so a page that crashes on
/// every load cannot spin in a tight reload loop.
const CRASH_RELOAD_LIMIT: usize = 3;
const CRASH_RELOAD_WINDOW: Duration = Duration::from_secs(30);

#[derive(Default)]
struct CrashReload {
    recent: VecDeque<Instant>,
}

impl CrashReload {
    /// Records a crash at `now` and returns whether the page should be
    /// reloaded automatically.
    fn should_reload(&mut self, now: Instant) -> bool {
        while self
            .recent
            .front()
            .is_some_and(|&at| now.saturating_duration_since(at) >= CRASH_RELOAD_WINDOW)
        {
            self.recent.pop_front();
        }
        if self.recent.len() >= CRASH_RELOAD_LIMIT {
            return false;
        }
        self.recent.push_back(now);
        true
    }
}

/// A window showing one page. Dropping it closes it (`close`).
pub struct PageWindow {
    pub web_view: Rc<WebView>,
    native: current::window::PageWindow,
    // What `watch_crash` was given.
    crash_watch: WatchList,
    // What `watch_page_gone` was given.
    gone_watch: WatchList,
}

impl PageWindow {
    /// A window of `web_view` (`Page::web_view`), of `kind`, not shown yet.
    /// Its content is as `size` says, and fills the window: the title bar is
    /// the page's to draw, and it places the window's buttons
    /// (`macos_set_buttons`), and has the keyboard as the window is shown,
    /// unless a tab was given it. `should_close` answers the window's close button.
    pub fn open(
        web_view: WebView,
        title: &str,
        size: WindowSize,
        kind: WindowKind,
        should_close: impl Fn() -> bool + 'static,
    ) -> PageWindow {
        let web_view = Rc::new(web_view);
        let native = current::window::PageWindow::open(&web_view, title, size, kind, should_close);

        // The page shows the window once it has drawn what it shows (`show`),
        // so it never opens blank or half drawn. A failed load or a crash
        // shows it too, or it would never open. Wren's `drawn` is too soon:
        // it is true from the page's first frame, before its UI is in it.
        let show = native.shower();
        // The page is not a tab, so nothing else would bring it back from a
        // crash. The handler cannot own the web view (it owns the handler),
        // so it holds it weakly.
        let reloaded = Rc::downgrade(&web_view);
        let crashed = Cell::new(false);
        let loading = Cell::new(false);
        let crash_reload = RefCell::new(CrashReload::default());
        let crash_watch: WatchList = Rc::default();
        let gone_watch: WatchList = Rc::default();
        let (on_crash, on_gone) = (crash_watch.clone(), gone_watch.clone());
        web_view.set_changed(Some(Box::new(move |state| {
            let now_crashed = state.crash != TabCrash::None;
            let crash_started = !crashed.replace(now_crashed) && now_crashed;
            let load_started = !loading.replace(state.loading) && state.loading;
            if crash_started && let Some(web_view) = reloaded.upgrade() {
                if crash_reload.borrow_mut().should_reload(Instant::now()) {
                    let _ = web_view.reload();
                } else {
                    eprintln!("Wren stopped reloading a page after repeated crashes.");
                }
                let watchers = on_crash.borrow().clone();
                for watch in watchers {
                    watch();
                }
            }
            if crash_started || load_started {
                let watchers = on_gone.borrow().clone();
                for watch in watchers {
                    watch();
                }
            }
            if state.load_error != 0 || state.crash != TabCrash::None {
                show();
            }
        })));

        PageWindow {
            web_view,
            native,
            crash_watch,
            gone_watch,
        }
    }

    /// Shows the window, in front and in use, once; later calls do nothing.
    pub fn show(&self) {
        self.native.show();
    }

    /// Takes the window off the screen, as the app quits; it keeps its
    /// frame.
    pub fn hide(&self) {
        self.native.hide();
    }

    /// Closes the window now, as dropping it does once nothing holds it.
    /// The page ends once the window has gone, which may be a moment
    /// later, as the platform animates the window closing. Closing it again
    /// does nothing more.
    pub fn close(&self) {
        self.native.close();
    }

    /// Asks the window to close as its close button does, running
    /// `should_close`.
    pub fn request_close(&self) {
        self.native.request_close();
    }

    /// Names the window, as the platform's window lists show it; the title
    /// bar does not, as it is the page's.
    pub fn set_title(&self, title: &str) {
        self.native.set_title(title);
    }

    /// Puts the window just below and right of `other` and at its size, as
    /// the platform cascades windows, keeping it on a screen. A window in
    /// full screen has no place to cascade from.
    pub fn cascade_from(&self, other: &PageWindow) {
        self.native.cascade_from(&other.native);
    }

    /// Gives the window a content area of `content` plus `extra_height`
    /// logical points/DIPs above it (such as a Mini Wren's toolbar), with its
    /// frame at `content`'s requested screen origin if a screen shows it there;
    /// or else cascaded from `near`, or else centred. A size less than the
    /// window's minimum gets the minimum.
    pub fn place_as_asked(
        &self,
        content: PopupContent,
        extra_height: f64,
        near: Option<&PageWindow>,
    ) {
        self.native
            .place_as_asked(content, extra_height, near.map(|near| &near.native));
    }

    /// Gives the window a content area of `size` (logical points/DIPs),
    /// centred on the pointer, on the screen it is on, and kept `margin`
    /// logical points/DIPs inside that screen's usable area on each side, made
    /// smaller to fit there if it must be. A size less than the window's
    /// minimum gets the minimum.
    pub fn place_at_pointer(&self, size: (f64, f64), margin: f64) {
        self.native.place_at_pointer(size, margin);
    }

    /// Gives the window a content area of `content` plus `extra_height`
    /// logical points/DIPs above it, its top edge and its middle staying where
    /// they are, but kept `margin` logical points/DIPs inside its screen's
    /// usable area on each side, made smaller to fit there if it must be. A
    /// size less than the window's minimum gets the minimum.
    pub fn resize_from_top(&self, content: PopupContent, extra_height: f64, margin: f64) {
        self.native.resize_from_top(content, extra_height, margin);
    }

    /// Puts the window where a restored Browser's window was, or where the
    /// window was when it was kept, back on a screen if that one has gone;
    /// without a position, only the size is its own. A size kept from
    /// before the window had a minimum grows to it.
    pub fn restore_frame(&self, bounds: RequestedBounds) {
        self.native.restore_frame(bounds);
    }

    /// Puts the window back at `saved`, restoring its normal bounds and
    /// maximised state if it was kept maximised.
    pub fn restore_saved_frame(&self, saved: SavedFrame) {
        self.restore_frame(saved.bounds);
        if saved.maximized {
            self.set_state(WindowState::Zoomed);
        }
    }

    /// How large the window's content area is, in logical points/DIPs, as the
    /// calls that size the window take it.
    pub fn content_size(&self) -> (f64, f64) {
        self.native.content_size()
    }

    /// Calls `resized` each time the user finishes resizing the window by
    /// its edges; not as the app sizes it, nor as its zoom button does.
    pub fn watch_resized(&self, resized: impl Fn() + 'static) {
        self.native.watch_resized(resized);
    }

    /// Where the window is and how large, in the platform's screen
    /// coordinates, and whether it is maximised, as `restore_saved_frame`
    /// takes it; none in full screen, whose frame is the screen's.
    pub fn frame(&self) -> Option<SavedFrame> {
        self.native.frame()
    }

    /// Whether the window is the one in use: the main window while the app
    /// is active, or under the key window (a sheet, or a bubble of
    /// Chromium's over it), as a panel is that has the keyboard with the app
    /// in the background. A window drawn by its key state alone would look
    /// left whenever a bubble opens.
    // Once the window has a Browser, Browser::is_active says this.
    pub fn is_active(&self) -> bool {
        self.native.is_active()
    }

    /// How much of the window other windows cover, from 0 to 1. Those that
    /// float over every app, that show what is behind them or that are the
    /// window's own don't count. None while the window is on no screen:
    /// minimised, or on another desktop.
    pub fn covered(&self) -> Option<f64> {
        let (window, in_front) = self.native.windows_in_front()?;
        Some(share_covered(window, &in_front))
    }

    /// Where the pointer is over the page, in points from its top left;
    /// None while it is outside the window.
    pub fn pointer(&self) -> Option<(f64, f64)> {
        let (x, y) = self.pointer_place()?;
        let (w, h) = self.content_size();
        ((0.0..=w).contains(&x) && (0.0..=h).contains(&y)).then_some((x, y))
    }

    /// Where the pointer is, as `pointer` says, but beyond the page too: a
    /// negative x is left of the window.
    pub fn pointer_place(&self) -> Option<(f64, f64)> {
        self.native.pointer_place()
    }

    /// Whether a mouse button is held down, wherever the pointer is.
    pub fn pointer_pressed(&self) -> bool {
        self.native.pointer_pressed()
    }

    /// Whether the pointer is the window's to answer: the window is in use,
    /// and the pointer is beyond it, or over it with no other window over
    /// it there. A window not in use has no part in it, even under it.
    pub fn owns_pointer(&self) -> bool {
        self.native.owns_pointer()
    }

    /// Calls `moved` as the pointer moves, over the window or beyond it,
    /// while the window is in use; and as it comes into use and goes out of
    /// it, when `owns_pointer` changes without a move. Nothing is watched
    /// while it is not in use.
    pub fn watch_pointer(&self, mt: MainThread, moved: impl Fn() + 'static) {
        self.native.watch_pointer(mt, moved);
    }

    /// Calls `changed` with is_active whenever it changes, once the platform
    /// has finished moving the focus between windows.
    pub fn watch_active(&self, mt: MainThread, changed: impl Fn(bool) + 'static) {
        self.native.watch_active(mt, changed);
    }

    /// Calls `changed` each time the user picks another accent colour
    /// (`platform::accent_colour`), while the window is open.
    pub fn watch_accent_colour(&self, changed: impl Fn() + 'static) {
        self.native.watch_accent_colour(changed);
    }

    /// Calls `crashed` each time the page crashes.
    pub fn watch_crash(&self, crashed: impl Fn() + 'static) {
        self.crash_watch.borrow_mut().push(Rc::new(crashed));
    }

    /// Calls `gone` each time the page goes, with whatever it held: as it
    /// crashes, and as another load starts, such as a reload from DevTools
    /// or the dev server.
    pub fn watch_page_gone(&self, gone: impl Fn() + 'static) {
        self.gone_watch.borrow_mut().push(Rc::new(gone));
    }

    /// Brings the window to the front, and the app with it, as Chrome does
    /// for a window Chromium wants in front.
    pub fn bring_forward(&self) {
        self.native.bring_forward();
    }

    /// Whether the window is full screen, or going to be.
    pub fn is_full_screen(&self) -> bool {
        self.native.is_full_screen()
    }

    /// Calls `changed` as the window starts to go full screen and to come
    /// back, so the page can lay itself out for it as it does.
    pub fn watch_full_screen(&self, changed: impl Fn(bool) + 'static) {
        self.native.watch_full_screen(changed);
    }

    /// Calls `changed` once the window has gone full screen or come back, or
    /// failed to, with whether it is.
    pub fn watch_full_screen_finished(&self, changed: impl Fn(bool) + 'static) {
        self.native.watch_full_screen_finished(changed);
    }

    /// Lets the user take the window into full screen, or keeps it out:
    /// not allowed, it can still show over another app's window in full
    /// screen. A window in full screen is kept out once it has left.
    pub fn allow_full_screen(&self, allowed: bool) {
        self.native.allow_full_screen(allowed);
    }

    /// Takes the window into full screen or out of it, unless it is so
    /// already or going to be.
    pub fn set_full_screen(&self, full_screen: bool) {
        self.native.set_full_screen(full_screen);
    }

    /// Minimises the window, zooms it to fill its screen as its zoom button
    /// does, or brings it back to neither, out of full screen too. Zoomed,
    /// a window in full screen stays so.
    pub fn set_state(&self, state: WindowState) {
        self.native.set_state(state);
    }

    /// Maximises the window, or restores it if already maximised.
    pub fn toggle_maximize(&self) {
        let next = if self.is_maximized() {
            WindowState::Normal
        } else {
            WindowState::Zoomed
        };
        self.set_state(next);
    }

    /// Draws what shows through the page as in use or not, as the page
    /// draws itself. macOS only; a no-op on Windows, where DWM tracks
    /// activation via `WM_NCACTIVATE`.
    pub fn macos_set_active(&self, active: bool) {
        self.native.macos_set_active(active);
    }

    /// Dark or light, as the page's colours are: the blur behind the page
    /// and the window's buttons follow it. The window keeps the system's
    /// appearance, so what is drawn over it (menus, sheets, Chromium's
    /// bubbles) is light or dark as the system is.
    pub fn set_dark(&self, dark: bool) {
        self.native.set_dark(dark);
    }

    /// Draws `backdrop` behind the page; a window opens with
    /// `Backdrop::Window`.
    pub fn set_backdrop(&self, backdrop: Backdrop) {
        self.native.set_backdrop(backdrop);
    }

    /// Whether the platform draws a backdrop behind the page. Where it
    /// can't, as before Windows 11 22H2, the page draws its own background.
    /// It never changes.
    pub fn has_backdrop(&self) -> bool {
        self.native.has_backdrop()
    }

    /// Puts macOS's close, minimise and zoom buttons with the close button's
    /// top left at (x, y), in points from the window's top left, and keeps
    /// them there; or, with no place, hides them (full screen, once the window
    /// is back). One call for both, so they change in the same frame. A no-op
    /// on other platforms.
    pub fn macos_set_buttons(&self, at: Option<(f64, f64)>) {
        self.native.macos_set_buttons(at);
    }

    /// Whether the window is maximised: at the size its maximise button
    /// gives it, which on macOS is its zoom button's.
    pub fn is_maximized(&self) -> bool {
        self.native.is_maximized()
    }

    /// Calls `changed` when the window maximises or restores.
    pub fn watch_maximized(&self, changed: impl Fn(bool) + 'static) {
        self.native.watch_maximized(changed);
    }

    /// Positions Windows' transparent layered `HTMAXBUTTON` overlay over the
    /// page's maximise button (in client logical DIPs) so Windows 11 Snap
    /// Layouts trigger on hover, or hides it for `None`. A no-op on macOS.
    pub fn windows_set_maximize_button(&self, rect: Option<(f64, f64, f64, f64)>) {
        self.native.windows_set_maximize_button(rect);
    }

    /// Whether the pointer is currently over Windows' layered maximise button
    /// overlay. Always false on macOS.
    pub fn windows_is_maximize_hovered(&self) -> bool {
        self.native.windows_is_maximize_hovered()
    }

    /// Calls `changed` when the pointer enters or leaves Windows' layered
    /// maximise button overlay. Never on macOS.
    pub fn windows_watch_maximize_hovered(&self, changed: impl Fn(bool) + 'static) {
        self.native.windows_watch_maximize_hovered(changed);
    }

    /// Opens Windows' system menu for the window at client logical DIPs
    /// `at`. A no-op on macOS.
    pub fn windows_show_system_menu(&self, at: (f64, f64)) {
        self.native.windows_show_system_menu(at);
    }
}

// The share of `window` that `in_front` cover between them, by the points of a
// grid over it: they overlap, so their areas don't add up.
fn share_covered(window: WindowBounds, in_front: &[WindowBounds]) -> f64 {
    const POINTS: u32 = 40;
    let at = |from: f64, to: f64, point: u32| {
        from + (to - from) * (f64::from(point) + 0.5) / f64::from(POINTS)
    };
    let covered = (0..POINTS * POINTS)
        .filter(|point| {
            let x = at(window.left, window.right, point % POINTS);
            let y = at(window.top, window.bottom, point / POINTS);
            in_front.iter().any(|over| {
                (over.left..over.right).contains(&x) && (over.top..over.bottom).contains(&y)
            })
        })
        .count();
    covered as f64 / f64::from(POINTS * POINTS)
}

/// From now on, a window that is shown or brought forward, by Wren or by
/// Chromium, leaves the app where it is, behind the other apps' windows and
/// without the keyboard. For a run started behind the user's windows
/// (testing/), which a window coming in front would interrupt. Windows
/// starts no run behind, and does nothing.
pub fn stay_behind() {
    current::window::stay_behind();
}

/// Closes the key window, as its close button does, if it is a window of
/// its own that shows none of `pages`: the About panel, or a DevTools
/// window, which ⌘W closes in place of a tab. A sheet or a bubble over a
/// page's window stays. Whether it closed one.
pub fn close_other_key_window<'a>(pages: impl IntoIterator<Item = &'a PageWindow>) -> bool {
    current::window::close_other_key_window(pages.into_iter().map(|page| &page.native))
}

/// The window of Chromium's undocked DevTools, showing its Browser's tab.
/// Its close button closes the Browser, and the app drops the window once
/// Chromium has (`browser_closed`).
pub struct DevToolsWindow(current::window::DevToolsWindow);

impl DevToolsWindow {
    /// Opens the window, in front, sized as Chromium asks for it.
    pub fn new(browser: Browser) -> DevToolsWindow {
        DevToolsWindow(current::window::DevToolsWindow::new(browser))
    }

    /// Shows the Browser's active tab in the window, named for it.
    pub fn show_active_tab(&self) {
        self.0.show_active_tab();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn bounds(left: f64, top: f64, right: f64, bottom: f64) -> WindowBounds {
        WindowBounds {
            left,
            top,
            right,
            bottom,
        }
    }

    const WINDOW: WindowBounds = bounds(-100.0, 50.0, 900.0, 850.0);

    #[test]
    fn a_window_is_covered_by_what_is_over_it() {
        assert_eq!(share_covered(WINDOW, &[]), 0.0);
        assert_eq!(share_covered(WINDOW, &[WINDOW]), 1.0);
        let beside = bounds(900.0, 50.0, 1900.0, 850.0);
        assert_eq!(share_covered(WINDOW, &[beside]), 0.0);
        let left_half = bounds(-500.0, 0.0, 400.0, 1000.0);
        assert_eq!(share_covered(WINDOW, &[left_half]), 0.5);
    }

    #[test]
    fn windows_over_each_other_count_once() {
        let left_half = bounds(-100.0, 50.0, 400.0, 850.0);
        let left_quarter = bounds(-100.0, 50.0, 150.0, 850.0);
        let right_half = bounds(400.0, 50.0, 900.0, 850.0);
        assert_eq!(share_covered(WINDOW, &[left_half, left_quarter]), 0.5);
        assert_eq!(share_covered(WINDOW, &[left_half, right_half]), 1.0);
    }

    #[test]
    fn rapid_crash_reloads_are_capped_and_recover_after_window() {
        let mut limiter = CrashReload::default();
        let start = Instant::now();
        for i in 0..CRASH_RELOAD_LIMIT {
            assert!(limiter.should_reload(start + Duration::from_secs(i as u64)));
        }
        assert!(!limiter.should_reload(start + Duration::from_secs(CRASH_RELOAD_LIMIT as u64)));
        // Once the first crash ages past the window, automatic reload resumes.
        assert!(limiter.should_reload(start + CRASH_RELOAD_WINDOW));
    }
}
