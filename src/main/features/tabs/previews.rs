// Pictures of tabs' pages, for the page to draw a tab by where its icon is
// too little, as the tab switcher does (pages/tab_images.rs keeps and serves
// them). Each tab's is taken as it stops being shown, as the user leaves it
// for another, and is stale once its page changes after. What draws them
// asks for one (`request`): a tab with none, a stale one, or the one shown
// has its picture taken then, in the background too, and the old one stands
// in until it comes. A discarded, crashed or unloaded tab has no page
// shown, so none is taken. What draws a tab with none shows its icon.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use wren::{Browser, BrowserTab, CaptureOptions, ImageFormat, TabCrash};

use super::{placeholder, roles, split_of};
use crate::app::State;

/// The largest a picture is, in pixels, wide or high: for a card of 160
/// points at 2x, such as the tab switcher's, which a split's halves share.
const SIZE: u32 = 320;

type Taken = Box<dyn FnOnce(Option<String>)>;

/// Active-tab tracking and in-flight captures for tab previews.
#[derive(Clone, Default)]
pub(crate) struct Previews(Rc<Inner>);

#[derive(Default)]
struct Inner {
    // Each Browser's active tab, as it was last seen.
    active: RefCell<HashMap<Browser, BrowserTab>>,
    // The tabs whose picture is being taken, with what waits for it: one
    // picture at a time for a tab, which all who asked get.
    taking: RefCell<HashMap<BrowserTab, Vec<Taken>>>,
}

/// Takes a picture of each tab `browser` stopped showing, if its active tab
/// changed since it was last seen: those shown with the one that was
/// active (`shown_with`) and no longer.
pub fn follow_active(state: &State, browser: &Browser) {
    let Some(now) = browser.active_tab() else {
        return;
    };
    let before = state
        .tabs
        .previews
        .0
        .active
        .borrow_mut()
        .insert(browser.clone(), now);
    let Some(before) = before.filter(|before| *before != now) else {
        return;
    };
    for tab in shown_with(state, before) {
        if !is_shown(state, tab) && tab.browser().as_ref() == Some(browser) {
            take(state, tab, Box::new(drop));
        }
    }
}

/// Notes that the tab's page changed, so its picture is stale: a new page,
/// or one done loading.
pub fn page_changed(state: &State, tab: BrowserTab) {
    state.pages.previews.mark_stale(tab.id());
}

/// The ID the tab's picture is served at now, if it has one. If it has
/// none, or it may not be the page as it is (stale, or the tab is shown),
/// a new one is taken, and `then` gets its ID; or None if the tab gave
/// none, and keeps the one it had.
pub fn request(
    state: &State,
    tab: BrowserTab,
    then: impl FnOnce(Option<String>) + 'static,
) -> Option<String> {
    let kept = state.pages.previews.of(tab.id());
    let fresh = kept.as_ref().is_some_and(|(_, fresh)| *fresh) && !is_shown(state, tab);
    if !fresh {
        take(state, tab, Box::new(then));
    }
    kept.map(|(name, _)| name)
}

/// Forgets a Browser's active tab, as it closes.
pub fn forget(state: &State, browser: &Browser) {
    state.tabs.previews.0.active.borrow_mut().remove(browser);
}

// Whether a picture of the tab may be taken: it has a page, not discarded,
// crashed or unloaded. Capturing an unloaded tab would load it, only for a
// card.
fn can_take(state: &State, tab: BrowserTab) -> bool {
    !placeholder::is_placeholder(state, tab)
        && tab
            .state()
            .is_ok_and(|state| !state.discarded && !state.unloaded && state.crash == TabCrash::None)
}

// Whether the tab is on show in its Browser (`shown_with` its active tab).
fn is_shown(state: &State, tab: BrowserTab) -> bool {
    tab.browser()
        .and_then(|browser| browser.active_tab())
        .is_some_and(|active| shown_with(state, active).contains(&tab))
}

// The tabs on show while `active` is its Browser's active tab: it, the
// halves of its split, and the tab behind it if it is a peek, darkened
// round it.
fn shown_with(state: &State, active: BrowserTab) -> Vec<BrowserTab> {
    let mut shown = vec![active];
    if let Some(split) = split_of(active).and_then(|split| split.state().ok()) {
        shown.extend([split.first, split.second].into_iter().flatten());
    }
    shown.extend(roles::behind(state, active));
    shown
}

// Takes a picture of the tab's page, no more than `SIZE` pixels wide or
// high, and keeps it, in place of the one it had, and gives `then` its ID.
// One being taken already gives `then` that one's. One that may not be
// taken (`can_take`), or gives none, keeps the one it had.
fn take(app: &State, tab: BrowserTab, then: Taken) {
    if !can_take(app, tab) {
        return then(None);
    }
    let state = &app.tabs.previews;
    let previews = &app.pages.previews;
    let taking = {
        let mut taking = state.0.taking.borrow_mut();
        match taking.get_mut(&tab) {
            Some(waiting) => {
                waiting.push(then);
                true
            }
            None => {
                taking.insert(tab, vec![then]);
                false
            }
        }
    };
    if taking {
        return;
    }
    let options = CaptureOptions {
        max_width: SIZE,
        max_height: SIZE,
        format: ImageFormat::Jpeg,
        // It stays in the app's own UI.
        ignore_policy: true,
        ..Default::default()
    };
    let previews = previews.clone();
    let state = state.clone();
    tab.capture(&options, move |image| {
        let name = image.ok().map(|image| previews.keep(tab.id(), image.data));
        let waiting = state.0.taking.borrow_mut().remove(&tab);
        for then in waiting.unwrap_or_default() {
            then(name.clone());
        }
    });
}
