// Which page a handler is for: how it finds its window, and the Browser in
// front there, each time a call comes. A handler can't own either, as the
// window owns the page and its handlers.

use std::rc::{Rc, Weak};

use wren::{Browser, MainThread};

use crate::app::State;
use crate::features::analytics;
use crate::features::windows::{self, BrowserWindow, WindowId};
use crate::platform::PageWindow;

/// The window a page is in, as its handlers find it again: not the window
/// itself, which owns the page and its handlers.
#[derive(Clone)]
pub struct WindowRef {
    state: Weak<State>,
    pub(super) id: WindowId,
}

impl WindowRef {
    pub fn new(state: &Rc<State>, id: WindowId) -> WindowRef {
        WindowRef {
            state: Rc::downgrade(state),
            id,
        }
    }

    /// The app's state, unless the app is closing.
    pub(super) fn state(&self) -> Result<Rc<State>, &'static str> {
        self.state.upgrade().ok_or("The app is closing.")
    }
}

/// Runs a handler with the page's window, or fails the call once it is gone.
pub fn with_window<A>(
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

/// Runs a handler with the page's window and its Browser in front, or fails
/// the call while there is none.
pub fn with_browser<A>(
    window: &WindowRef,
    handler: impl FnOnce(&BrowserWindow, &Browser) -> Result<A, String>,
) -> Result<A, String> {
    with_window(window, |found| {
        let browser = found.browser().ok_or("The window has no Browser yet.")?;
        handler(found, &browser)
    })
}

/// How a page's handlers find its window again, which they cannot own: a
/// browser window's, or a window's that its feature owns (`PageWindowRef`).
pub trait PageRef: Clone + 'static {
    /// The app, or why it is gone.
    fn app(&self) -> Result<Rc<State>, String>;

    /// Runs `run` with the page's window, or fails once it is gone.
    fn with_page<A>(&self, run: impl FnOnce(&PageWindow) -> Result<A, String>)
    -> Result<A, String>;

    /// Shows the window, once its page has drawn what it shows.
    fn show(&self) -> Result<(), String> {
        let state = self.app()?;
        self.with_page(|page| {
            page.show();
            analytics::window_shown(&state);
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
        let state = self.state()?;
        with_window(self, |window| {
            window.show(&state);
            Ok(())
        })
    }

    fn close(&self, mt: MainThread) -> Result<(), String> {
        windows::close(&self.state()?, mt, self.id);
        Ok(())
    }
}

// Onboarding, Settings and the visualiser each own a page window directly. A handler
// belongs to the window that registered it, even if another opens later.
#[derive(Clone)]
pub struct PageWindowRef {
    state: Weak<State>,
    pub(super) window: Weak<PageWindow>,
}

impl PageWindowRef {
    pub fn new(state: &Rc<State>, window: &Rc<PageWindow>) -> PageWindowRef {
        PageWindowRef {
            state: Rc::downgrade(state),
            window: Rc::downgrade(window),
        }
    }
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
