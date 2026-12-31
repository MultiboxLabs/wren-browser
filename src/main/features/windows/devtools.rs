// Chromium's undocked DevTools: a Browser of its own, which gets a plain
// window (`platform::DevToolsWindow`) that shows its active tab, and goes as
// its Browser closes.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use wren::Browser;

use crate::platform::DevToolsWindow;

/// The windows of undocked DevTools, each by its Browser.
#[derive(Default)]
pub struct DevTools {
    windows: RefCell<HashMap<Browser, Rc<DevToolsWindow>>>,
}

impl DevTools {
    /// Makes a window for `browser`, which Chromium opened for DevTools.
    pub fn opened(&self, browser: Browser) {
        let window = Rc::new(DevToolsWindow::new(browser.clone()));
        self.windows.borrow_mut().insert(browser, window);
    }

    /// Every Browser of undocked DevTools, always in the same order.
    pub fn browsers(&self) -> Vec<Browser> {
        let mut browsers: Vec<Browser> = self.windows.borrow().keys().cloned().collect();
        browsers.sort_by_key(Browser::id);
        browsers
    }

    /// Shows `browser`'s active tab in its window, as its tabs change, if
    /// it is DevTools'.
    pub fn tabs_changed(&self, browser: &Browser) {
        let window = self.windows.borrow().get(browser).cloned();
        if let Some(window) = window {
            window.show_active_tab();
        }
    }

    /// Drops `browser`'s window as it closes. Whether it was DevTools'.
    pub fn closed(&self, browser: &Browser) -> bool {
        let window = self.windows.borrow_mut().remove(browser);
        window.is_some()
    }
}
