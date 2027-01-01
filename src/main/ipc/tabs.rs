// The page's tabs: each of the window's Browsers' tabs, in order, with their
// groups, splits, open pins and peeks, which the page asks for once
// (`tabs.list`). As Chromium changes them (windows/changes.rs), each batch of
// changes tells the page what it changed of each Browser (`TabChanges`): the
// tabs that changed, or which tab is active, or the whole list again when
// its structure or order changed. The calls that act on tabs are in
// browser.rs.

use serde::Serialize;
use ts_rs::TS;
use wren::{
    Browser, BrowserTab, Change, ChangeKind, SignInWithApple, TabAlerts, TabCrash, TabFields,
    TabInfo, TabState, WebView,
};

use super::contract::{WebViewEvent, contract, on, send_measured};
use super::groups::Group;
use super::splits::Split;
use super::window::page_space;
use super::{WindowRef, with_window};
use crate::app::State;
use crate::db::{PinId, SpaceId};
use crate::features::peeks;
use crate::features::pins;
use crate::features::sidebar::items::carry;
use crate::features::tabs::roles::{self, Role};
use crate::features::tabs::{back, divider, rows};
use crate::features::windows::{BrowserWindow, Place};

contract! {
    /// The tabs of each of the window's Browsers, and none for its place in
    /// front if that has no Browser and none on the way.
    call GetTabs = "tabs.list" {} -> Vec<Tabs>;
    /// Hears one Browser's tabs again, as their structure or order changes.
    event TabsListed = "tabs.list" (Tabs);
    /// Hears tabs whose fields changed.
    event FieldsChanged = "tabs.changed" (TabsChanged);
    /// Hears another tab become active.
    event Activated = "tabs.active" (ActiveChanged);
}

/// A tab as the window draws it.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "BrowserTab")]
pub struct Tab {
    id: i32,
    title: String,
    url: String,
    /// Its favicon's icon ID (`iconUrl`), if it has one.
    favicon: Option<String>,
    /// Its page loads, from the start of a navigation to the page's load
    /// event, while Chromium would show its spinner and Stop button. An
    /// iframe that loads after the page has loaded doesn't count.
    loading: bool,
    /// How far its page's load has got, in whole percent from 1 to 100 while
    /// `loading`, and 0 otherwise.
    progress: i32,
    /// Go Back does something: goes back in its history, or returns to the
    /// tab that opened it (tabs/back.rs).
    can_go_back: bool,
    can_go_forward: bool,
    crashed: bool,
    /// Its page was let go to free its memory, and waits to load again until
    /// the tab is selected (tabs/unload.rs).
    discarded: bool,
    /// A native Sign in with Apple request is in progress for this page.
    signing_in_with_apple: bool,
    /// Its page captures a window or a screen.
    capturing_screen: bool,
    /// Something captures its page, such as a call it is shared to.
    being_captured: bool,
    /// Its page records from the camera.
    camera: bool,
    /// Its page records from the microphone.
    microphone: bool,
    /// Its page plays sound, or just did, muted or not.
    audible: bool,
    /// Its sound is muted.
    muted: bool,
    /// Its group's ID, if it is in one.
    group: Option<String>,
    /// Its split's ID, if it is in one.
    split: Option<String>,
    /// The name of its row, which it shares with the tabs beside it in a
    /// window laid out as a stack (tabs/rows.rs). No other layout reads it.
    row: String,
    /// How wide its page is in it, as a share of its room, once the user has
    /// resized it.
    width: Option<f64>,
    /// Where the page draws it.
    role: PageRole,
    /// What a drag of it to another window names it by; the app renews it as
    /// each drag ends (sidebar/items/carry.rs).
    carry: Option<String>,
}

/// Where the page draws a tab, from what the tab is (tabs/roles.rs): in the
/// sidebar's list, on the row of the pin it is open for (`PinLink`), in front
/// of another tab, its favicon on that tab's row (`Peek`), or nowhere. A
/// hidden one is the Browser's placeholder, which shows the space empty while
/// it is active, or a tab closing for a pin that has gone. Every tab is listed
/// unless its role says otherwise, so none is left out of the list by mistake.
#[derive(Clone, Copy, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "TabRole")]
pub enum PageRole {
    Listed,
    Pin,
    Peek,
    Hidden,
}

impl From<Role> for PageRole {
    fn from(role: Role) -> PageRole {
        match role {
            Role::Listed => PageRole::Listed,
            Role::Pin(_) => PageRole::Pin,
            Role::Peek { .. } => PageRole::Peek,
            Role::Placeholder | Role::Leaving => PageRole::Hidden,
        }
    }
}

/// The tabs of one of the window's Browsers, in its order, and which is
/// active.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "BrowserTabs")]
pub struct Tabs {
    /// The Browser's ID, which names its side panel's element; none while
    /// the window's space has no Browser.
    browser: Option<i32>,
    /// The space they are the tabs of, so the page never shows them as
    /// another's while it switches; a window on a profile's made-up one.
    space: Option<SpaceId>,
    /// They are the tabs of the place in front, which the window shows. The
    /// page takes the last tabs said so as the window's, as they come
    /// before the window says it is on their space.
    front: bool,
    tabs: Vec<Tab>,
    active: Option<i32>,
    /// The tab whose page has the whole window, if one has.
    full_screen: Option<i32>,
    /// The groups of `tabs`, in their order.
    groups: Vec<Group>,
    /// The splits of `tabs`, in their order.
    splits: Vec<Split>,
    /// The pins open in the Browser, each with its tabs.
    links: Vec<Link>,
    /// The peeks of `tabs`, in their order.
    peeks: Vec<Peek>,
}

/// Tabs of one of the window's Browsers whose fields changed, each whole, and
/// its open pins, which a tab's address changes (`PinLink.away`).
#[derive(Serialize, TS)]
pub struct TabsChanged {
    /// The space they are the tabs of, as `BrowserTabs.space`.
    space: Option<SpaceId>,
    tabs: Vec<Tab>,
    links: Vec<Link>,
}

/// Another tab of one of the window's Browsers became active, the order of its
/// tabs as it was.
#[derive(Serialize, TS)]
pub struct ActiveChanged {
    /// The space they are the tabs of, as `BrowserTabs.space`.
    space: Option<SpaceId>,
    active: Option<i32>,
}

/// A pin open in the Browser: its tab, or a split pin's two, and whether
/// each is away from the pin's page.
#[derive(Serialize, TS)]
#[ts(rename = "PinLink")]
struct Link {
    pin: PinId,
    tabs: Vec<i32>,
    away: Vec<bool>,
}

/// A peek, drawn in front of `behind`, the tab that opened it, until it is
/// closed, expanded or split.
#[derive(Serialize, TS)]
struct Peek {
    tab: i32,
    behind: i32,
    /// Where the pointer was over the window's page as it came, in points from
    /// its top left, which it grows out of; null if it was beyond the page.
    from: Option<(i32, i32)>,
    /// It is back where it left the page behind from, as after a login, and
    /// takes that page's place once it fills the tab.
    returned: bool,
}

pub fn handle(web_view: &WebView, window: &WindowRef) {
    on(web_view, window, |page, _: GetTabs| {
        with_window(page, |window| Ok(every_tab_list(&*page.state()?, window)))
    });
}

/// The fields of a tab the window draws.
fn drawn() -> TabFields {
    TabFields::TITLE
        | TabFields::URL
        | TabFields::FAVICON
        | TabFields::SHOWS_LOADING
        | TabFields::LOAD_PROGRESS
        | TabFields::NAVIGATION_HISTORY
        | TabFields::CRASHED
        | TabFields::DISCARDED
        | TabFields::SIGN_IN_WITH_APPLE
        | TabFields::ALERTS
        | TabFields::MUTED
        | structure()
}

/// The fields of a tab that change the list's structure: which rows there
/// are, and which tabs are pins', as Chromium's pinning changes with a
/// tab's role.
fn structure() -> TabFields {
    TabFields::GROUP | TabFields::SPLIT | TabFields::PINNED
}

/// What one batch of Chromium's changes says of a Browser's tabs, heard
/// change by change, then told to the page in as few messages as say it.
#[derive(Default)]
pub struct TabChanges {
    // Tabs were added, removed or moved, or another became active.
    listed: bool,
    // The list's structure changed, or the tab in full screen.
    whole: bool,
    // Tabs whose displayed state changed.
    changed: Vec<BrowserTab>,
}

impl TabChanges {
    /// Hears one of the Browser's changes.
    pub fn hear(&mut self, state: &State, change: &Change) {
        match change.kind {
            ChangeKind::Tabs => self.listed = true,
            // The page draws a split at its own ratio while its divider
            // is dragged, and is sent it as the drag ends.
            ChangeKind::Split
                if change
                    .split
                    .is_some_and(|split| divider::is_dragged(state, split)) => {}
            ChangeKind::Group | ChangeKind::Split | ChangeKind::Fullscreen => self.whole = true,
            ChangeKind::Tab => {
                let Some(tab) = change.tab else { return };
                if change.tab_fields.intersects(structure()) {
                    self.whole = true;
                } else if change.tab_fields.intersects(drawn()) && !self.changed.contains(&tab) {
                    self.changed.push(tab);
                }
            }
            _ => {}
        }
    }

    /// Hears that the app changed a field of `tab` itself, which Chromium
    /// does not tell of: its token, renewed (sidebar/items/carry.rs).
    pub fn hear_tab(&mut self, tab: BrowserTab) {
        if !self.changed.contains(&tab) {
            self.changed.push(tab);
        }
    }

    /// Hears that the app changed a field of a group itself, as `hear_tab`.
    /// A group's fields go to the page only with the whole list.
    pub fn hear_group(&mut self) {
        self.whole = true;
    }

    /// Hears that tab roles settled during this batch (`tabs::changed`), so the
    /// whole list is sent once with the rest of the batch.
    pub fn hear_roles(&mut self) {
        self.whole = true;
    }

    /// Whether the changes heard may have changed which tabs there are.
    pub fn may_list_tabs(&self) -> bool {
        self.listed || self.whole
    }

    /// Tells the page what the changes heard changed of `browser`'s tabs.
    /// The whole list goes when its structure changed, or its tabs or their
    /// order, or when the page has not been sent it yet, so has nothing to
    /// change; it says all the rest. Otherwise, which tab is active, if
    /// that changed, and the tabs that changed.
    pub fn send(self, state: &State, window: &BrowserWindow, browser: &Browser) {
        if !self.listed && !self.whole && self.changed.is_empty() {
            return;
        }
        let page = &window.told.tabs;
        let reordered = || {
            let ids: Vec<i32> = crate::features::tabs::all(browser)
                .into_iter()
                .map(BrowserTab::id)
                .collect();
            !page.is_order(browser, &ids)
        };
        if self.whole || !page.has_order(browser) || (self.listed && reordered()) {
            return send_tabs(state, window, browser);
        }
        let space = page_space(window.place_of(browser));
        if self.listed {
            let active = browser.active_tab().map(BrowserTab::id);
            send_counted::<Activated>(window, &ActiveChanged { space, active });
        }
        if !self.changed.is_empty() {
            let tabs: Vec<Tab> = self
                .changed
                .into_iter()
                .filter_map(|tab| tab.info().ok().map(|info| tab_of(state, window, info)))
                .collect();
            if !tabs.is_empty() {
                let changed = TabsChanged {
                    space,
                    tabs,
                    links: links(state, browser),
                };
                send_counted::<FieldsChanged>(window, &changed);
            }
        }
    }
}

/// Tells the page the tabs changed: which there are, their order, a tab's
/// title, address, or state, or which is active.
pub fn send_tabs(state: &State, window: &BrowserWindow, browser: &Browser) {
    if let Some(tabs) = tab_list(state, window, browser) {
        send_counted::<TabsListed>(window, &tabs);
    }
}

/// Tells the page there are no tabs: its space has no Browser.
pub fn send_no_tabs(window: &BrowserWindow) {
    let tabs = no_tabs(page_space(window.place()), true);
    send_counted::<TabsListed>(window, &tabs);
}

/// Tells the page that `place`, behind the one in front, has no tabs: its
/// Browser has closed.
pub fn send_no_tabs_for(window: &BrowserWindow, place: &Place) {
    let tabs = no_tabs(page_space(Some(place.clone())), false);
    send_counted::<TabsListed>(window, &tabs);
}

// Sends the page a message of its tabs, whose size a performance run counts.
fn send_counted<E: WebViewEvent>(window: &BrowserWindow, value: &E::Value) {
    let length = send_measured::<E>(&window.page.web_view, value);
    if let Some(counts) = &window.perf_counts {
        counts.sent(length);
    }
}

// The tabs of a space without a Browser, in front or not.
fn no_tabs(space: Option<SpaceId>, front: bool) -> Tabs {
    Tabs {
        browser: None,
        space,
        front,
        tabs: Vec::new(),
        active: None,
        full_screen: None,
        groups: Vec::new(),
        splits: Vec::new(),
        links: Vec::new(),
        peeks: Vec::new(),
    }
}

// The tabs of each of the window's Browsers. Its place in front without
// one has none, unless one is on the way: the page waits for its tabs.
fn every_tab_list(state: &State, window: &BrowserWindow) -> Vec<Tabs> {
    let mut every: Vec<Tabs> = window
        .browsers()
        .iter()
        .filter_map(|browser| tab_list(state, window, browser))
        .collect();
    if let Some(place) = window.place()
        && window.browser().is_none()
        && !window.is_opening(&place)
    {
        every.push(no_tabs(page_space(Some(place)), true));
    }
    every
}

// The Browser's tabs, whole, which the page is sent: their IDs are kept as
// the order the page has (`PageTabs::listed`). Returns None on error without
// overwriting `window.told.tabs` or sending an empty list.
fn tab_list(state: &State, window: &BrowserWindow, browser: &Browser) -> Option<Tabs> {
    let snapshot = match browser.tabs() {
        Ok(snapshot) => snapshot,
        Err(error) => {
            eprintln!("Wren could not read a Browser's tabs: {error:?}");
            return None;
        }
    };
    let tabs: Vec<Tab> = snapshot
        .tabs
        .into_iter()
        .map(|info| tab_of(state, window, info))
        .collect();
    window
        .told
        .tabs
        .listed(browser, tabs.iter().map(|tab| tab.id).collect());
    Some(Tabs {
        browser: Some(browser.id()),
        space: page_space(window.place_of(browser)),
        front: window.is_front(browser),
        tabs,
        active: snapshot.active_tab.map(BrowserTab::id),
        full_screen: browser.fullscreen_tab().map(BrowserTab::id),
        groups: snapshot
            .groups
            .into_iter()
            .map(|group| Group::from_info(state, group))
            .collect(),
        splits: snapshot
            .splits
            .into_iter()
            .filter_map(Split::from_info)
            .collect(),
        links: links(state, browser),
        peeks: roles::peeks(state, browser)
            .into_iter()
            .map(|(tab, behind)| Peek {
                tab: tab.id(),
                behind: behind.id(),
                from: roles::peek_from(state, tab),
                returned: peeks::has_returned(state, tab),
            })
            .collect(),
    })
}

// A tab as the list draws it, from a snapshot read once by the caller.
fn tab_of(app: &State, window: &BrowserWindow, info: TabInfo) -> Tab {
    let tab = info.id;
    let state = info.state;
    let alert = |alert| state.alerts.contains(alert);
    Tab {
        id: tab.id(),
        title: info.title,
        url: info.url,
        favicon: window.told.tabs.favicon(&app.pages.icons, tab),
        loading: state.shows_loading,
        progress: state.load_progress,
        can_go_back: back::can_go_back_in(window, &state),
        can_go_forward: state.can_go_forward,
        crashed: state.crash != TabCrash::None,
        discarded: state.discarded,
        signing_in_with_apple: state.sign_in_with_apple == SignInWithApple::SigningIn,
        capturing_screen: alert(TabAlerts::CAPTURING_SCREEN),
        being_captured: alert(TabAlerts::BEING_CAPTURED),
        camera: alert(TabAlerts::CAMERA),
        microphone: alert(TabAlerts::MICROPHONE),
        audible: alert(TabAlerts::AUDIBLE),
        muted: state.muted,
        group: state.group.map(|group| group.to_string()),
        split: state.split.map(|split| split.to_string()),
        row: rows::of(app, &info.persistent_id, state.split),
        width: rows::width_of(app, &info.persistent_id),
        role: role_for_page(app, tab, &state),
        carry: carry::tab_token(app, tab),
    }
}

// Where the page draws `tab`. A debug build also says when Chromium's
// pinning and the tab's role disagree, which the pins settle as they follow
// each change (`pins::settle`): one that lasts is a mistake in
// what gives the roles.
fn role_for_page(app: &State, tab: BrowserTab, state: &TabState) -> PageRole {
    let role = roles::of(app, tab);
    let pinned = roles::expects_pinned(role);
    if cfg!(debug_assertions) && state.pinned != pinned {
        eprintln!(
            "Wren has a tab whose role and pinning disagree: {role:?}, pinned {}.",
            state.pinned
        );
    }
    PageRole::from(role)
}

// The pins open in the Browser, by their tabs' IDs of this launch.
fn links(state: &State, browser: &Browser) -> Vec<Link> {
    pins::open_pins(state, browser)
        .into_iter()
        .map(|open| Link {
            pin: open.pin,
            tabs: open.tabs.into_iter().map(BrowserTab::id).collect(),
            away: open.away,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample_tab(id: i32, role: PageRole) -> Tab {
        Tab {
            id,
            title: "Wren".into(),
            url: "https://wrenbrowser.com".into(),
            favicon: Some("icon-1".into()),
            loading: true,
            progress: 42,
            can_go_back: true,
            can_go_forward: false,
            crashed: false,
            discarded: true,
            signing_in_with_apple: true,
            capturing_screen: true,
            being_captured: false,
            camera: true,
            microphone: false,
            audible: true,
            muted: false,
            group: Some("g1".into()),
            split: None,
            row: "r1".into(),
            width: Some(0.75),
            role,
            carry: Some("tok".into()),
        }
    }

    #[test]
    fn tab_and_tabs_serialize_with_camel_case_and_roles() {
        let tab = sample_tab(7, PageRole::Peek);
        assert_eq!(
            serde_json::to_value(&tab).unwrap(),
            json!({
                "id": 7,
                "title": "Wren",
                "url": "https://wrenbrowser.com",
                "favicon": "icon-1",
                "loading": true,
                "progress": 42,
                "canGoBack": true,
                "canGoForward": false,
                "crashed": false,
                "discarded": true,
                "signingInWithApple": true,
                "capturingScreen": true,
                "beingCaptured": false,
                "camera": true,
                "microphone": false,
                "audible": true,
                "muted": false,
                "group": "g1",
                "split": null,
                "row": "r1",
                "width": 0.75,
                "role": "peek",
                "carry": "tok"
            })
        );

        assert_eq!(
            serde_json::to_value(PageRole::Listed).unwrap(),
            json!("listed")
        );
        assert_eq!(serde_json::to_value(PageRole::Pin).unwrap(), json!("pin"));
        assert_eq!(
            serde_json::to_value(PageRole::Hidden).unwrap(),
            json!("hidden")
        );

        let empty = no_tabs(Some(3), true);
        assert_eq!(
            serde_json::to_value(&empty).unwrap(),
            json!({
                "browser": null,
                "space": 3,
                "front": true,
                "tabs": [],
                "active": null,
                "fullScreen": null,
                "groups": [],
                "splits": [],
                "links": [],
                "peeks": []
            })
        );
    }

    #[test]
    fn tabs_changed_active_changed_link_and_peek_serialize_cleanly() {
        let changed = TabsChanged {
            space: Some(2),
            tabs: vec![sample_tab(1, PageRole::Listed)],
            links: vec![Link {
                pin: 9,
                tabs: vec![1, 2],
                away: vec![false, true],
            }],
        };
        let value = serde_json::to_value(&changed).unwrap();
        assert_eq!(value["space"], json!(2));
        assert_eq!(
            value["links"][0],
            json!({ "pin": 9, "tabs": [1, 2], "away": [false, true] })
        );

        let active = ActiveChanged {
            space: None,
            active: Some(5),
        };
        assert_eq!(
            serde_json::to_value(&active).unwrap(),
            json!({ "space": null, "active": 5 })
        );

        let peek = Peek {
            tab: 11,
            behind: 10,
            from: Some((120, 240)),
            returned: false,
        };
        assert_eq!(
            serde_json::to_value(&peek).unwrap(),
            json!({ "tab": 11, "behind": 10, "from": [120, 240], "returned": false })
        );
    }
}
