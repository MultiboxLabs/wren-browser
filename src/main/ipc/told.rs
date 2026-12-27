// What a window's page has been told, which its window keeps
// (`BrowserWindow::told`), so the same is not sent again.
//
// Of its tabs, beyond what Chromium's tab snapshots carry: each tab's
// favicon ID (pages/icons.rs), and the order of each Browser's tabs it was
// last sent whole. The tabs' messages (tabs.rs) read it, so a list sent
// again copies a tab's favicon PNG only when Chromium says it changed, and
// a switch of tabs that leaves the order as it was says only which tab is
// active. The window keeps it for every tab of its Browsers, and forgets a
// tab once it is in none of them, and a Browser once it isn't the window's.
//
// Of its downloads (downloads.rs): the shelf's list and the history, as
// each was last sent.
//
// Of its media (media.rs): the tabs that have any.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use wren::{Browser, BrowserTab, Change, ChangeKind, TabFields};

use crate::features::downloads;
use crate::features::windows::BrowserWindow;
use crate::pages::icons::Icons;

/// What a window's page has been told.
#[derive(Default)]
pub struct Told {
    /// Of its tabs.
    pub(super) tabs: PageTabs,
    // The downloads it was told of last, the shelf's and the history; None
    // until it has been told any.
    downloads: RefCell<Option<Vec<downloads::Item>>>,
    history: RefCell<Option<Vec<downloads::Item>>>,
    /// Of its media: the tabs that have any.
    pub(super) media: RefCell<HashSet<BrowserTab>>,
}

impl Told {
    /// Notes `list` as the downloads the page is told of. None if it was
    /// told the same last, and need not be again; else the IDs of those that
    /// have started since it was told last, none the first time.
    pub fn note_downloads(&self, list: &[downloads::Item]) -> Option<Vec<String>> {
        let mut sent = self.downloads.borrow_mut();
        if sent.as_deref() == Some(list) {
            return None;
        }
        let started = sent
            .as_deref()
            .map_or_else(Vec::new, |before| downloads::started(before, list));
        *sent = Some(list.to_vec());
        Some(started)
    }

    /// Notes `history` as the download history the page is told of. False
    /// if it was told the same last, and need not be again.
    pub fn note_history(&self, history: &[downloads::Item]) -> bool {
        let mut sent = self.history.borrow_mut();
        if sent.as_deref() == Some(history) {
            return false;
        }
        *sent = Some(history.to_vec());
        true
    }

    /// Notes `changed`, downloads of the history the page was told of, as
    /// they are now, and answers those that differ from what it was told,
    /// for it to hear. None if it was told no history, or of none of these,
    /// and must be told the history whole.
    pub fn note_history_changes(
        &self,
        changed: Vec<downloads::Item>,
    ) -> Option<Vec<downloads::Item>> {
        let mut sent = self.history.borrow_mut();
        let sent = sent.as_mut()?;
        let mut news = Vec::new();
        for item in changed {
            let told = sent.iter_mut().find(|told| told.id() == item.id())?;
            if *told != item {
                *told = item.clone();
                news.push(item);
            }
        }
        Some(news)
    }
}

/// What a window's page has been told of its tabs.
#[derive(Default)]
pub struct PageTabs {
    // Each tab's favicon icon ID (or None for no favicon), by tab ID.
    favicons: RefCell<HashMap<i32, Option<String>>>,
    // Each Browser's tab IDs, in order, by the Browser's ID.
    orders: RefCell<HashMap<i32, Vec<i32>>>,
}

impl PageTabs {
    /// `tab`'s favicon's icon ID, or none: read from Chromium the first time,
    /// and again after `changed` says its favicon changed.
    pub fn favicon(&self, icons: &Icons, tab: BrowserTab) -> Option<String> {
        let mut favicons = self.favicons.borrow_mut();
        favicons
            .entry(tab.id())
            .or_insert_with(|| tab.favicon_png().map(|png| icons.id(png)))
            .clone()
    }

    /// Chromium says `fields` of `tab` changed: its kept favicon is read
    /// again when next asked for if it changed.
    pub fn changed(&self, tab: BrowserTab, fields: TabFields) {
        if fields.contains(TabFields::FAVICON) {
            self.favicons.borrow_mut().remove(&tab.id());
        }
    }

    /// The page was sent `browser`'s tabs whole, of `ids`, in order.
    pub fn listed(&self, browser: &Browser, ids: Vec<i32>) {
        self.orders.borrow_mut().insert(browser.id(), ids);
    }

    /// Whether the page has been sent `browser`'s tabs whole.
    pub fn has_order(&self, browser: &Browser) -> bool {
        self.orders.borrow().contains_key(&browser.id())
    }

    /// Whether `ids` are the tabs, in order, the page was last sent of
    /// `browser`.
    pub fn is_order(&self, browser: &Browser, ids: &[i32]) -> bool {
        self.orders
            .borrow()
            .get(&browser.id())
            .is_some_and(|kept| kept == ids)
    }

    /// Whether `browser` now holds a tab it did not when its list was last
    /// sent.
    pub fn has_new_tab(&self, browser: &Browser) -> bool {
        let orders = self.orders.borrow();
        let Some(kept) = orders.get(&browser.id()) else {
            return true;
        };
        crate::features::tabs::all(browser)
            .into_iter()
            .any(|tab| !kept.contains(&tab.id()))
    }

    /// Forgets the tabs in none of `browsers`, the window's, and the
    /// Browsers that aren't among them.
    pub fn forget_closed(&self, browsers: &[Browser]) {
        let open: HashSet<i32> = browsers
            .iter()
            .flat_map(crate::features::tabs::all)
            .map(BrowserTab::id)
            .collect();
        self.favicons.borrow_mut().retain(|id, _| open.contains(id));
        let kept: HashSet<i32> = browsers.iter().map(Browser::id).collect();
        self.orders.borrow_mut().retain(|id, _| kept.contains(id));
    }
}

/// Forgets cached tab state in `window` invalidated by `changes`, or belonging
/// to tabs and Browsers that closed. Must run for each batch before any page is
/// told of its tabs.
pub fn forget_changed(window: &BrowserWindow, changes: &[Change]) {
    let mut closed = false;
    for change in changes {
        let Some(browser) = &change.browser else {
            continue;
        };
        if !window.has_browser(browser) {
            continue;
        }
        if let Some(tab) = change.tab {
            window.told.tabs.changed(tab, change.tab_fields);
        }
        closed |= change.kind == ChangeKind::Tabs;
    }
    if closed {
        window.told.tabs.forget_closed(&window.browsers());
    }
}

/// Whether `browser` now holds a tab that `window`'s page was not sent in the
/// last full tab list.
pub fn has_new_tab(window: &BrowserWindow, browser: &Browser) -> bool {
    window.told.tabs.has_new_tab(browser)
}
