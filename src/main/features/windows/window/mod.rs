// A browser window: its page, and the Browsers it shows, at most one for each
// place it has been on (place.rs): each space, or the one profile it shows.
// All are attached to the page's view; the current place's is in front, and
// the rest wait in the background. A place can be without one: its last tab
// closed, or the window has not opened a tab in it. A window of spaces can
// also be on no space, while the user makes one, with every Browser in the
// background. Each Browser carries the window's key and its place in its
// session tag, so a restore puts it back (tag.rs). Whether the pointer is
// over what floats out from the window's edge is hover.rs's.
//
// A Mini Wren shows one Browser that is not a tabbed window (`MiniWren`),
// on its profile's place. It is never kept, and is not a tabbed window
// (`windows::Kind`).

mod hover;
mod place;
mod tag;

pub use hover::HoverRegions;
pub use place::Place;
pub use tag::Tag;

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use serde::Serialize;
use ts_rs::TS;
use wren::{Browser, BrowserTab, BubbleAnchor, Error, RequestedBounds, WindowState};

use crate::db::SpaceId;
use crate::features::omnibox::WindowOmnibox;
use crate::features::tabs::input::{self, InputLock, WindowInputLocks};
use crate::features::tabs::media::WindowMedia;
use crate::features::tabs::placeholder;
use crate::features::tabs::top_colour::TopColours;
use crate::ipc::Told;
use crate::platform::{PageWindow, PopupContent};
use crate::testing::PageCounts;

use hover::EdgeHover;

/// The page's mark on its page info button, which the site's bubbles (page
/// info, permission prompts, its QR code, casting it), the extensions menu
/// and unpinned extensions' popups hang off. A pinned extension's button is
/// marked "extension:<id>" (features/address/field.tsx).
const PAGE_INFO: &str = "page-info";

/// Tells a window from the others for as long as the app runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WindowId(pub u64);

/// Callback notified once an opening Browser finishes or fails.
pub type BrowserWaiter<B = Browser> = Box<dyn FnOnce(Result<B, String>)>;

/// Outcome of requesting to open a Browser for a place.
pub enum OpenStart<B = Browser> {
    /// Already open; the caller gets the Browser immediately.
    Open(B, BrowserWaiter<B>),
    /// Already opening; the waiter was queued behind the in-flight open.
    Queued,
    /// The caller started opening this place and owns finishing or failing it.
    Started,
}

/// What a window has for a place: its Browser, or one on the way.
enum Slot<B = Browser> {
    Opening(Vec<BrowserWaiter<B>>),
    Open(B),
}

fn begin_opening_in<B: Clone>(
    places: &mut HashMap<Place, Slot<B>>,
    place: &Place,
    waiter: BrowserWaiter<B>,
) -> OpenStart<B> {
    match places.get_mut(place) {
        Some(Slot::Open(browser)) => OpenStart::Open(browser.clone(), waiter),
        Some(Slot::Opening(waiters)) => {
            waiters.push(waiter);
            OpenStart::Queued
        }
        None => {
            places.insert(place.clone(), Slot::Opening(vec![waiter]));
            OpenStart::Started
        }
    }
}

fn take_waiters_in<B>(
    places: &mut HashMap<Place, Slot<B>>,
    place: &Place,
) -> Vec<BrowserWaiter<B>> {
    match places.get_mut(place) {
        Some(Slot::Opening(waiters)) => std::mem::take(waiters),
        _ => Vec::new(),
    }
}

fn take_failed_opening<B>(
    places: &mut HashMap<Place, Slot<B>>,
    place: &Place,
) -> Vec<BrowserWaiter<B>> {
    if matches!(places.get(place), Some(Slot::Opening(_))) {
        match places.remove(place) {
            Some(Slot::Opening(waiters)) => waiters,
            _ => Vec::new(),
        }
    } else {
        Vec::new()
    }
}

fn take_all_failed_opening<B>(places: &mut HashMap<Place, Slot<B>>) -> Vec<BrowserWaiter<B>> {
    let opening_places: Vec<Place> = places
        .iter()
        .filter(|(_, slot)| matches!(slot, Slot::Opening(_)))
        .map(|(place, _)| place.clone())
        .collect();
    let mut out = Vec::new();
    for place in opening_places {
        if let Some(Slot::Opening(list)) = places.remove(&place) {
            out.extend(list);
        }
    }
    out
}

/// What makes a window a Mini Wren, for a page's popup, an extension's
/// popup window, an installed app's window, a link from another app or New
/// Mini Wren, drawn with a toolbar and no sidebar (pages/ui/mini-wren.tsx).
/// The page reads it (`appWindow.miniWren`).
#[derive(Clone, Copy, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "WindowMiniWren")]
pub struct MiniWren {
    /// The space it was opened from, whose colour its accents are, and
    /// where what it opens goes.
    pub space: Option<SpaceId>,
    /// Whether its toolbar shows its page's address, which opens the
    /// omnibox for it, with page info: Chrome gives a page's popup a
    /// location bar, and the rest only a title.
    pub address: bool,
    /// The logical page size (points/DIPs) for a Mini Wren Wren opened itself,
    /// kept so leaving the New Tab page restores it without round-tripping
    /// through Chromium's platform-coordinate bounds.
    #[serde(skip)]
    pub page_size: Option<(f64, f64)>,
}

/// What a window has in front.
enum Front {
    /// Nothing yet: the window the app opens at startup, until its first
    /// Browser gives it a place.
    Waiting,
    /// A space, or the one profile the window shows.
    Place(Place),
    /// No space, while the user makes one; `left` is the space it was on.
    NewSpace { left: SpaceId },
}

pub struct BrowserWindow {
    pub id: WindowId,
    /// Its row in the database, which lasts across launches as its ID does
    /// not.
    pub key: String,
    pub page: PageWindow,
    // Whether the pointer is over the floating sidebar, or at the edge
    // that brings it out.
    sidebar_hover: EdgeHover,
    // Whether the pointer is over the top bar that hides by itself, or at
    // the edge that brings it out.
    top_bar_hover: EdgeHover,
    /// What its page has been told, of its tabs and its downloads
    /// (ipc/told.rs).
    pub told: Told,
    /// Per-window omnibox state (features/omnibox/).
    pub omnibox: WindowOmnibox,
    /// The locks it holds on all its tabs' input (tabs/input.rs).
    pub input_locks: WindowInputLocks,
    /// The tabs whose page's top colour its page follows
    /// (tabs/top_colour.rs).
    pub top_colours: TopColours,
    /// Per-window tabs with playable media (tabs/media.rs).
    pub media: WindowMedia,
    places: RefCell<HashMap<Place, Slot>>,
    // A window on a profile has only that place in front, ever.
    front: RefCell<Front>,
    // Whether a Browser has come to the window, and given it its frame.
    framed: Cell<bool>,
    // The user closed the window: it goes once its Browsers have.
    closing: Cell<bool>,
    // Closing because its profile was deleted: never quits the app on remove.
    gone_profile: Cell<bool>,
    // Whether the window went full screen for a page, and comes back once
    // the page is done; not so for full screen the user chose.
    full_screen_for_page: Cell<bool>,
    // Where the window was asked to be while it was full screen, to go
    // once it is back (`move_to`, `resize_from_top`).
    frame_after_full_screen: Cell<Option<Frame>>,
    // Chromium wants the window minimised once it is shown: a Browser it
    // opened or restored so (windows/request.rs).
    minimized_when_shown: Cell<bool>,
    // The page has drawn, and the window been shown (ipc/window.rs).
    shown: Cell<bool>,
    mini_wren: Option<MiniWren>,
    // A Mini Wren on the New Tab page, drawn as the omnibox alone
    // (`mini_wren::follow_new_tab_page`).
    empty_mini_wren: Cell<bool>,
    /// What its page is sent, counted during a performance run (perf.rs).
    pub perf_counts: Option<PageCounts>,
}

impl BrowserWindow {
    /// `place`: none for the window that waits for its first Browser.
    /// `framed`: the window has its frame already, from the database, and a
    /// Browser's does not move it. `mini_wren`: it is a Mini Wren.
    /// `perf_counts`: this is a performance run, which counts what the page
    /// is sent.
    pub fn new(
        id: WindowId,
        key: String,
        page: PageWindow,
        place: Option<Place>,
        framed: bool,
        mini_wren: Option<MiniWren>,
        perf_counts: Option<PageCounts>,
    ) -> BrowserWindow {
        BrowserWindow {
            id,
            key,
            page,
            sidebar_hover: EdgeHover::default(),
            top_bar_hover: EdgeHover::default(),
            told: Told::default(),
            omnibox: WindowOmnibox::default(),
            input_locks: WindowInputLocks::default(),
            top_colours: TopColours::default(),
            media: WindowMedia::default(),
            places: RefCell::default(),
            front: RefCell::new(place.map_or(Front::Waiting, Front::Place)),
            framed: Cell::new(framed),
            closing: Cell::default(),
            gone_profile: Cell::default(),
            full_screen_for_page: Cell::default(),
            frame_after_full_screen: Cell::default(),
            minimized_when_shown: Cell::default(),
            shown: Cell::default(),
            mini_wren,
            empty_mini_wren: Cell::default(),
            perf_counts,
        }
    }

    /// What makes it a Mini Wren, if it is one.
    pub fn mini_wren(&self) -> Option<MiniWren> {
        self.mini_wren
    }

    pub fn is_mini_wren(&self) -> bool {
        self.mini_wren.is_some()
    }

    /// Whether the window is persisted across launches: tabbed windows on
    /// spaces or persistent profiles, never Mini Wrens or off-the-record
    /// windows.
    pub fn is_kept(&self) -> bool {
        !self.is_mini_wren() && !self.place().is_some_and(|place| place.is_off_the_record())
    }

    /// Whether it is a Mini Wren on the New Tab page, drawn as the omnibox
    /// alone (`mini_wren::follow_new_tab_page`). Never so for a
    /// browser window: `active_tab` says whether that shows a tab.
    pub fn is_empty_mini_wren(&self) -> bool {
        self.empty_mini_wren.get()
    }

    /// Notes whether a Mini Wren is on the New Tab page; answers whether
    /// that changed.
    pub fn set_empty_mini_wren(&self, empty: bool) -> bool {
        self.empty_mini_wren.replace(empty) != empty
    }

    /// The place in front, if the window is on one.
    pub fn place(&self) -> Option<Place> {
        match &*self.front.borrow() {
            Front::Place(place) => Some(place.clone()),
            Front::Waiting | Front::NewSpace { .. } => None,
        }
    }

    /// The space in front, if the window is on one.
    pub fn space(&self) -> Option<SpaceId> {
        self.place()?.space()
    }

    /// Whether the window waits for its first Browser to give it a place.
    pub fn is_waiting(&self) -> bool {
        matches!(*self.front.borrow(), Front::Waiting)
    }

    /// Whether the window shows one profile, and never switches.
    pub fn is_profile_window(&self) -> bool {
        matches!(*self.front.borrow(), Front::Place(Place::Profile { .. }))
    }

    /// The space the window left to make one, while it is on no space.
    pub fn left_space(&self) -> Option<SpaceId> {
        match *self.front.borrow() {
            Front::NewSpace { left } => Some(left),
            Front::Waiting | Front::Place(_) => None,
        }
    }

    /// The Browser in front, the current place's, whose tabs the page shows.
    pub fn browser(&self) -> Option<Browser> {
        self.browser_of(&self.place()?)
    }

    /// The Browser in front, if the current place has tabs of its own in it.
    /// A place without has no Browser (none made yet, or one that failed to
    /// open), or one holding only its placeholder. This is the one check for a
    /// place with no tabs; `active_tab` says whether the window shows one, and
    /// `browser` is for what needs a Browser to ask, tabs or not.
    pub fn browser_with_tabs(&self, state: &crate::app::State) -> Option<Browser> {
        self.browser()
            .filter(|browser| placeholder::has_tabs(state, browser))
    }

    /// The active tab of the place in front, if it has one: none with no
    /// Browser, or while its placeholder is active, beside other tabs or not,
    /// and the window shows the place empty.
    pub fn active_tab(&self, state: &crate::app::State) -> Option<BrowserTab> {
        let tab = self.browser()?.active_tab()?;
        (!placeholder::is_placeholder(state, tab)).then_some(tab)
    }

    /// The window's Browser for `place`, if it has one open.
    pub fn browser_of(&self, place: &Place) -> Option<Browser> {
        match self.places.borrow().get(place) {
            Some(Slot::Open(browser)) => Some(browser.clone()),
            _ => None,
        }
    }

    /// The place `browser` is the window's Browser for.
    pub fn place_of(&self, browser: &Browser) -> Option<Place> {
        self.places
            .borrow()
            .iter()
            .find(|(_, slot)| matches!(slot, Slot::Open(each) if each == browser))
            .map(|(place, _)| place.clone())
    }

    /// The space `browser` is the window's Browser for, if it is a space's.
    pub fn space_of(&self, browser: &Browser) -> Option<SpaceId> {
        self.place_of(browser)?.space()
    }

    /// The space what the window's `browser` opens goes to: the space it
    /// is the Browser for, or a Mini Wren's, the one it was opened from.
    pub fn space_opened_from(&self, browser: &Browser) -> Option<SpaceId> {
        match self.mini_wren {
            Some(mini_wren) => mini_wren.space,
            None => self.space_of(browser),
        }
    }

    /// Whether `browser` is one of the window's.
    pub fn has_browser(&self, browser: &Browser) -> bool {
        self.place_of(browser).is_some()
    }

    /// The spaces the window has a Browser open for.
    pub fn open_spaces(&self) -> Vec<SpaceId> {
        let places = self.places.borrow();
        let mut open: Vec<SpaceId> = places
            .iter()
            .filter(|(_, slot)| matches!(slot, Slot::Open(_)))
            .filter_map(|(place, _)| place.space())
            .collect();
        open.sort_unstable();
        open
    }

    /// Whether the window has a Browser open, for any place.
    pub fn has_browsers(&self) -> bool {
        self.places
            .borrow()
            .values()
            .any(|slot| matches!(slot, Slot::Open(_)))
    }

    /// The window's open Browsers, of every place.
    pub fn browsers(&self) -> Vec<Browser> {
        self.places
            .borrow()
            .values()
            .filter_map(|slot| match slot {
                Slot::Open(browser) => Some(browser.clone()),
                Slot::Opening(_) => None,
            })
            .collect()
    }

    /// Closes the window's Browsers, all or none, as a page's "Leave site?"
    /// may keep them open. The window goes as the last of them closes
    /// (`browser_closed`, close.rs), and then `closed` runs; if they stay,
    /// the window stays as it was. A close asked again while one asks is
    /// let be.
    pub fn close_browsers(self: &Rc<Self>, closed: impl FnOnce() + 'static) {
        if self.closing.replace(true) {
            return;
        }
        let window = self.clone();
        Browser::close_all(&self.browsers(), move |result| match result {
            Ok(()) => closed(),
            Err(error) => {
                window.closing.set(false);
                if error != Error::Cancelled {
                    eprintln!("Wren could not close a window's Browsers: {error:?}");
                }
            }
        });
    }

    /// Moves and sizes the window to `frame`, as Chromium asked; in full
    /// screen, once it has left it, as its frame is the screen's until then.
    pub fn move_to(&self, frame: RequestedBounds) {
        self.set_frame(Frame::Requested(frame));
    }

    /// Grows or shrinks the window to `content` plus `extra_height` logical
    /// points/DIPs from its top, kept `margin` logical points/DIPs inside its
    /// screen; in full screen, once it has left it.
    pub fn resize_from_top(&self, content: PopupContent, extra_height: f64, margin: f64) {
        self.set_frame(Frame::FromTop {
            content,
            extra_height,
            margin,
        });
    }

    // Puts the window at `frame`, or leaves full screen to put it there
    // once it has.
    fn set_frame(&self, frame: Frame) {
        if self.page.is_full_screen() {
            self.frame_after_full_screen.set(Some(frame));
            self.page.set_full_screen(false);
        } else {
            frame.apply(&self.page);
        }
    }

    /// Sets the regions that reveal or keep the floating sidebar open, and
    /// answers whether the pointer is over them now.
    pub fn follow_sidebar_hover(&self, regions: HoverRegions) -> bool {
        self.sidebar_hover.follow(&self.page, regions)
    }

    /// Re-checks whether the pointer is over the floating sidebar; returns
    /// `Some(over)` only when the state changed.
    pub fn check_sidebar_hover(&self) -> Option<bool> {
        self.sidebar_hover.check(&self.page)
    }

    /// Sets the regions that reveal or keep the auto-hiding top bar open, and
    /// answers whether the pointer is over them now.
    pub fn follow_top_bar_hover(&self, regions: HoverRegions) -> bool {
        self.top_bar_hover.follow(&self.page, regions)
    }

    /// Re-checks whether the pointer is over the auto-hiding top bar; returns
    /// `Some(over)` only when the state changed.
    pub fn check_top_bar_hover(&self) -> Option<bool> {
        self.top_bar_hover.check(&self.page)
    }

    /// Shows the window as the page has drawn it, the first time: minimised
    /// if Chromium wants it so, and notes startup time in analytics.
    pub fn show(&self, state: &crate::app::State) {
        self.page.show();
        self.shown.set(true);
        if self.minimized_when_shown.take() {
            self.page.set_state(WindowState::Minimized);
        }
        crate::features::analytics::window_shown(state);
    }

    /// Minimises the window as Chromium wants for a Browser it opened or
    /// restored so: now if it is shown, else as it is.
    pub fn minimize_when_shown(&self) {
        if self.shown.get() {
            self.page.set_state(WindowState::Minimized);
        } else {
            self.minimized_when_shown.set(true);
        }
    }

    /// Whether the user closed the window, which waits for its Browsers.
    pub fn is_closing(&self) -> bool {
        self.closing.get()
    }

    /// Marks the window as closing for paths without open Browsers to close;
    /// returns `true` only on the first transition to closing.
    pub fn mark_closing(&self) -> bool {
        !self.closing.replace(true)
    }

    /// Notes that the window is closing because its profile was deleted, so
    /// removing it never quits the app on Windows.
    pub fn mark_gone_profile(&self) {
        self.gone_profile.set(true);
    }

    /// Whether the window is closing because its profile was deleted.
    pub fn is_gone_profile(&self) -> bool {
        self.gone_profile.get()
    }

    /// Whether `browser` is the one in front.
    pub fn is_front(&self, browser: &Browser) -> bool {
        self.browser().as_ref() == Some(browser)
    }

    /// Whether one of Chromium's browser-modal dialogs is open over the
    /// Browser in front, such as an extension's install prompt. As Chrome
    /// blocks its window, the app blocks its own UI of the window then: its
    /// page, and the main menu's items for its tabs and spaces. Wren refuses
    /// clicks below the title bar, and Chromium's commands, itself.
    pub fn is_blocked(&self) -> bool {
        self.browser()
            .is_some_and(|browser| browser.has_modal_dialog())
    }

    /// Whether a dialog is up over the window: one of Chromium's, which
    /// blocks it (`is_blocked`), or one of Wren's, whose scrim locks its
    /// tabs' input.
    pub fn has_dialog(&self) -> bool {
        self.is_blocked() || self.input_locks.holds(InputLock::Dialog)
    }

    /// Starts opening a Browser for `place`, queues `waiter` behind one
    /// already on the way, or returns the already-open Browser.
    pub fn begin_opening(&self, place: &Place, waiter: BrowserWaiter) -> OpenStart {
        begin_opening_in(&mut self.places.borrow_mut(), place, waiter)
    }

    /// Takes queued waiters for `place` before installing its Browser so
    /// `places` is never borrowed while waiters run or drop.
    pub fn take_waiters(&self, place: &Place) -> Vec<BrowserWaiter> {
        take_waiters_in(&mut self.places.borrow_mut(), place)
    }

    /// Clears an in-flight `Slot::Opening` for `place` and fails every
    /// queued waiter with `reason`. Leaves an already-open Browser intact.
    pub fn fail_opening(&self, place: &Place, reason: &str) {
        let waiters = take_failed_opening(&mut self.places.borrow_mut(), place);
        for waiter in waiters {
            waiter(Err(reason.to_owned()));
        }
    }

    /// Clears every in-flight `Slot::Opening` on this window and fails its
    /// waiters with `reason`, called when the window is removed.
    pub fn fail_all_opening(&self, reason: &str) {
        let waiters = take_all_failed_opening(&mut self.places.borrow_mut());
        for waiter in waiters {
            waiter(Err(reason.to_owned()));
        }
    }

    /// Shows `browser` as the window's for `place`: in front if that is the
    /// current place, or the window waits for one, otherwise in the
    /// background.
    pub fn add(&self, state: &crate::app::State, place: Place, browser: Browser) {
        // Only persisted windows tag their Browsers for session restore. In a
        // run without the database's file none is, and a tag from before
        // stays, so the next run with the file puts the Browser back.
        if self.is_kept() && !place.is_off_the_record() && !state.db.fell_back() {
            Tag {
                window: Some((self.key.clone(), place.clone())),
            }
            .write(&browser);
        }
        browser.attach_to_view(Some(self.page.web_view.view()));
        self.name_anchors(&browser);
        // Its pages take a window that is full screen already without asking.
        if self.page.is_full_screen() {
            let _ = browser.set_fullscreen(true);
        }
        if self.is_waiting() {
            *self.front.borrow_mut() = Front::Place(place.clone());
        }
        if self.place().as_ref() != Some(&place) {
            let _ = browser.set_backgrounded(true);
        }
        // A restored window comes back where and as large as it was.
        if !self.framed.replace(true)
            && let Some(bounds) = browser.requested_bounds()
        {
            self.page.restore_frame(bounds);
        }
        input::follow(state, self, &browser);
        self.places.borrow_mut().insert(place, Slot::Open(browser));
    }

    /// Brings `space` forward, from a space or from none: the Browser in
    /// front goes to the background first, so two are never in front, then
    /// the space's comes forward if the window has one. Answers the Browser
    /// in front now. A window on a profile never switches: `show_space`
    /// refuses it.
    pub fn switch_to(&self, space: SpaceId) -> Option<Browser> {
        self.background_front();
        *self.front.borrow_mut() = Front::Place(Place::Space(space));
        let new = self.browser()?;
        let _ = new.set_backgrounded(false);
        Some(new)
    }

    /// Leaves the space in front for none, for the user to make one: its
    /// Browser goes to the background. A window not on a space stays as it
    /// is.
    pub fn leave_for_new_space(&self) {
        let Some(left) = self.space() else {
            return;
        };
        self.background_front();
        *self.front.borrow_mut() = Front::NewSpace { left };
    }

    // The Browser in front goes to the background.
    fn background_front(&self) {
        if let Some(old) = self.browser() {
            let _ = old.set_backgrounded(true);
        }
    }

    /// Forgets a Browser that has closed, and answers the place it was for.
    /// The current place stays the current place, without one.
    pub fn remove(&self, browser: &Browser) -> Option<Place> {
        self.omnibox.browser_closed(browser);
        let place = self.place_of(browser)?;
        self.places.borrow_mut().remove(&place);
        Some(place)
    }

    /// Forgets the window's Browser for `place`, or fails any in-flight
    /// opening for it, and answers the open Browser if there was one.
    pub fn forget(&self, place: &Place) -> Option<Browser> {
        let removed = self.places.borrow_mut().remove(place)?;
        match removed {
            Slot::Open(browser) => {
                self.omnibox.browser_closed(&browser);
                Some(browser)
            }
            Slot::Opening(waiters) => {
                for waiter in waiters {
                    waiter(Err("The space is gone.".to_owned()));
                }
                None
            }
        }
    }

    /// Whether a Browser for `place` is on the way, and still wanted.
    pub fn is_opening(&self, place: &Place) -> bool {
        matches!(self.places.borrow().get(place), Some(Slot::Opening(_)))
    }

    /// The spaces the window has a Browser for, or one on the way.
    pub fn kept_spaces(&self) -> Vec<SpaceId> {
        self.places
            .borrow()
            .keys()
            .filter_map(Place::space)
            .collect()
    }

    /// Whether the window goes full screen for a page of the Browser in front
    /// (`full_screen`), or comes back once the page is done with it; the
    /// change is the caller's to make. Full screen the user chose stays as
    /// the page leaves it.
    pub fn wants_full_screen_for_page(&self, full_screen: bool) -> bool {
        if !full_screen {
            return self.full_screen_for_page.replace(false);
        }
        if !self.page.is_full_screen() {
            self.full_screen_for_page.set(true);
        }
        true
    }

    /// Whether the window is full screen for a page, which hides the sidebar
    /// and the page's address bar, not because the user chose it.
    pub fn is_full_screen_for_page(&self) -> bool {
        self.full_screen_for_page.get()
    }

    /// Tells the Browsers the window has gone full screen or come back, once
    /// it has. Coming back takes their pages out of it too, and puts the
    /// window where Chromium asked it to be meanwhile (`move_to`).
    pub fn full_screen_finished(&self, full_screen: bool) {
        if !full_screen {
            self.full_screen_for_page.set(false);
            if let Some(frame) = self.frame_after_full_screen.take() {
                frame.apply(&self.page);
            }
        }
        for browser in self.browsers() {
            let _ = browser.set_fullscreen(full_screen);
        }
    }

    /// Names the page's marks as `browser`'s anchors. An extension's mark is
    /// named whether or not its button is shown: the page has the mark only
    /// while the button is pinned or popped out for a popup or dialog, which
    /// opens below it, and below the extensions anchor, page info's, while
    /// it has not. Wren pops the button out only for an action with no
    /// anchor of its own, so an unpinned one must not be named as another
    /// element. The page's marks are named once per extension.
    pub fn name_anchors(&self, browser: &Browser) {
        for (anchor, mark) in marks(browser) {
            let named = browser.set_anchor_element(&anchor, &self.page.web_view, Some(&mark));
            if let Err(error) = named {
                eprintln!("Wren named no anchor {}: {error:?}", anchor.name());
            }
        }
    }
}

// Where a window is asked to be (`BrowserWindow::set_frame`).
enum Frame {
    // As Chromium asked (`BrowserWindow::move_to`).
    Requested(RequestedBounds),
    // Grown or shrunk from its top (`BrowserWindow::resize_from_top`).
    FromTop {
        content: PopupContent,
        extra_height: f64,
        margin: f64,
    },
}

impl Frame {
    fn apply(self, page: &PageWindow) {
        match self {
            Frame::Requested(bounds) => page.restore_frame(bounds),
            Frame::FromTop {
                content,
                extra_height,
                margin,
            } => page.resize_from_top(content, extra_height, margin),
        }
    }
}

/// `browser`'s anchors, each with the name of the page's mark it is.
pub fn marks(browser: &Browser) -> Vec<(BubbleAnchor, String)> {
    let mut marks = vec![
        (BubbleAnchor::LOCATION, PAGE_INFO.to_owned()),
        (BubbleAnchor::QR_CODE, PAGE_INFO.to_owned()),
        (BubbleAnchor::CAST, PAGE_INFO.to_owned()),
        (BubbleAnchor::EXTENSIONS, PAGE_INFO.to_owned()),
    ];
    marks.extend(
        browser
            .extension_actions()
            .unwrap_or_default()
            .into_iter()
            .map(|action| {
                (
                    BubbleAnchor::extension_action(&action.id),
                    format!("extension:{}", action.id),
                )
            }),
    );
    marks
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(log: &Rc<RefCell<Vec<Result<u32, String>>>>) -> BrowserWaiter<u32> {
        let log = log.clone();
        Box::new(move |result| log.borrow_mut().push(result))
    }

    #[test]
    fn opening_slots_queue_drain_and_return_open_browsers() {
        let mut places: HashMap<Place, Slot<u32>> = HashMap::new();
        let space = Place::Space(1);
        let log = Rc::new(RefCell::new(Vec::new()));

        assert!(matches!(
            begin_opening_in(&mut places, &space, record(&log)),
            OpenStart::Started
        ));
        assert!(matches!(
            begin_opening_in(&mut places, &space, record(&log)),
            OpenStart::Queued
        ));

        let waiters = take_waiters_in(&mut places, &space);
        assert_eq!(waiters.len(), 2);
        assert!(take_waiters_in(&mut places, &space).is_empty());

        places.insert(space.clone(), Slot::Open(42));
        for waiter in waiters {
            waiter(Ok(42));
        }
        assert_eq!(*log.borrow(), vec![Ok(42), Ok(42)]);

        match begin_opening_in(&mut places, &space, record(&log)) {
            OpenStart::Open(browser, waiter) => {
                assert_eq!(browser, 42);
                waiter(Ok(browser));
            }
            _ => panic!("expected already-open slot"),
        }
        assert_eq!(*log.borrow(), vec![Ok(42), Ok(42), Ok(42)]);
    }

    #[test]
    fn failing_opening_slots_answers_waiters_without_touching_open_browsers() {
        let mut places: HashMap<Place, Slot<u32>> = HashMap::new();
        let opening_a = Place::Space(1);
        let opening_b = Place::Space(2);
        let open = Place::Space(3);
        let log = Rc::new(RefCell::new(Vec::new()));

        places.insert(open.clone(), Slot::Open(99));
        let _ = begin_opening_in(&mut places, &opening_a, record(&log));
        let _ = begin_opening_in(&mut places, &opening_a, record(&log));
        let _ = begin_opening_in(&mut places, &opening_b, record(&log));

        // Failing an open slot leaves it intact and returns no waiters.
        assert!(take_failed_opening(&mut places, &open).is_empty());
        assert!(matches!(places.get(&open), Some(Slot::Open(99))));

        for waiter in take_failed_opening(&mut places, &opening_a) {
            waiter(Err("failed".into()));
        }
        assert!(!places.contains_key(&opening_a));
        assert_eq!(log.borrow().len(), 2);

        for waiter in take_all_failed_opening(&mut places) {
            waiter(Err("closing".into()));
        }
        assert!(!places.contains_key(&opening_b));
        assert!(matches!(places.get(&open), Some(Slot::Open(99))));
        assert_eq!(
            *log.borrow(),
            vec![
                Err("failed".into()),
                Err("failed".into()),
                Err("closing".into()),
            ]
        );
    }
}
