// The browser windows that are open, Mini Wrens among them, found by their
// ID, by a Browser they show, or by use, of either `Kind`. A window is handed
// out as an `Rc`, so a caller keeps it past a call that closes it, and the
// set is never borrowed while one is used.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wren::Browser;

use super::devtools::DevTools;
use super::mini_wren::MiniWrens;
use super::{BrowserWindow, WindowId};

/// The windows a lookup by use chooses from.
#[derive(Clone, Copy)]
pub enum Kind {
    /// Tabbed windows alone, never a Mini Wren: the windows with spaces,
    /// tabs and the sidebar, where Chrome's New Tab and New Window go from
    /// a popup.
    Tabbed,
    /// Every window, Mini Wrens too.
    Any,
}

impl Kind {
    fn includes(self, window: &BrowserWindow) -> bool {
        match self {
            Kind::Tabbed => !window.is_mini_wren(),
            Kind::Any => true,
        }
    }
}

#[derive(Default)]
pub struct Windows {
    // Declared before `open` to preserve drop order.
    pub(crate) devtools: DevTools,
    // Oldest first.
    open: RefCell<Vec<Rc<BrowserWindow>>>,
    next_id: Cell<u64>,
    // The windows that have been in use, the last first, for when none is
    // (the app is in the background, or a window of no Browser, such as
    // Settings, is key).
    used: RefCell<Vec<WindowId>>,
    /// What Mini Wren keeps: its key, the ones asked for before the app
    /// could open them, and the app each goes back to (mini_wren/from_apps.rs).
    pub(crate) mini_wrens: MiniWrens,
    /// Profiles whose last session is being restored (session.rs).
    pub(crate) restoring: Cell<u32>,
    /// Pages to open in new tabs, held until the browsing window has its
    /// Browser (held_tabs.rs).
    pub(crate) held_tabs: RefCell<Vec<String>>,
}

impl Windows {
    /// An ID for a window about to open.
    pub fn next_id(&self) -> WindowId {
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        WindowId(id)
    }

    pub fn add(&self, window: BrowserWindow) {
        self.open.borrow_mut().push(Rc::new(window));
    }

    /// Forgets a window. Only `windows/close.rs::remove` may call this so
    /// every window leaves through one cleanup path.
    pub(super) fn remove(&self, id: WindowId) -> Option<Rc<BrowserWindow>> {
        let mut open = self.open.borrow_mut();
        let index = open.iter().position(|window| window.id == id)?;
        self.used.borrow_mut().retain(|used| *used != id);
        Some(open.remove(index))
    }

    pub fn get(&self, id: WindowId) -> Option<Rc<BrowserWindow>> {
        self.open.borrow().iter().find(|w| w.id == id).cloned()
    }

    /// The window showing `browser`.
    pub fn of(&self, browser: &Browser) -> Option<Rc<BrowserWindow>> {
        let open = self.open.borrow();
        open.iter().find(|w| w.has_browser(browser)).cloned()
    }

    /// The window whose key is `key`, unless the user is closing it.
    pub fn by_key(&self, key: &str) -> Option<Rc<BrowserWindow>> {
        let open = self.open.borrow();
        open.iter()
            .find(|w| w.key == key && !w.is_closing())
            .cloned()
    }

    /// The windows that are open now, oldest first.
    pub fn all(&self) -> Vec<Rc<BrowserWindow>> {
        self.open.borrow().clone()
    }

    pub fn len(&self) -> usize {
        self.open.borrow().len()
    }

    /// The window the app opens at startup, while it waits for its first
    /// Browser.
    pub fn waiting(&self) -> Option<Rc<BrowserWindow>> {
        self.open.borrow().iter().find(|w| w.is_waiting()).cloned()
    }

    /// Notes that window `id` is in use, as the one used last.
    pub fn set_used(&self, id: WindowId) {
        let mut used = self.used.borrow_mut();
        used.retain(|used| *used != id);
        used.insert(0, id);
    }

    /// The window in use, if one of `kind` is: the app is in front, and the
    /// window is key. None while a window of no Browser, such as Settings,
    /// is key.
    pub fn active(&self, kind: Kind) -> Option<Rc<BrowserWindow>> {
        let open = self.open.borrow();
        open.iter()
            .find(|w| w.page.is_active())
            .filter(|w| kind.includes(w))
            .cloned()
    }

    /// The window of `kind` used last: the one in use, or else the last
    /// that was, or else the oldest.
    pub fn last_used(&self, kind: Kind) -> Option<Rc<BrowserWindow>> {
        self.last_used_matching(kind, |_| true)
    }

    /// The window of `kind` matching `matching` used last: the one in use if
    /// it matches, or else the last matching one that was, or else the oldest.
    pub fn last_used_matching(
        &self,
        kind: Kind,
        matching: impl Fn(&BrowserWindow) -> bool,
    ) -> Option<Rc<BrowserWindow>> {
        self.active(kind).filter(|w| matching(w)).or_else(|| {
            let open = self.open.borrow();
            let used = self.used.borrow();
            used.iter()
                .filter_map(|id| open.iter().find(|w| w.id == *id))
                .chain(open.iter())
                .find(|w| kind.includes(w) && matching(w))
                .cloned()
        })
    }

    /// The window that takes what is opened for the user, a link or a tab,
    /// as `takes` says which may: the tabbed window used last if it may, or
    /// else the newest that may; never a Mini Wren.
    pub fn taking(&self, takes: impl Fn(&BrowserWindow) -> bool) -> Option<Rc<BrowserWindow>> {
        let takes = |window: &Rc<BrowserWindow>| !window.is_mini_wren() && takes(window);
        self.last_used(Kind::Tabbed).filter(takes).or_else(|| {
            let open = self.open.borrow();
            open.iter().rev().find(|window| takes(window)).cloned()
        })
    }
}
