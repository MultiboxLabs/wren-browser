// The omnibox: Wren's page draws the field and its list
// (features/omnibox/), and Chromium has the suggestions for what is typed
// in it. Opening one goes through Chromium, as Chrome does it, so history and
// search engines learn from it. What is here is when it opens and closes,
// where what is chosen opens, and which page has the keyboard after it. Its
// calls and messages are ipc/omnibox.rs's.

pub mod pedals;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use wren::{
    Browser, MainThread, OmniboxFlags, OmniboxResult, OpenDisposition, Suggestion, SuggestionKind,
};

use crate::app::State;
use crate::features::analytics::{self, Event, OmniboxPick, OpensIn};
use crate::features::tabs::{self, NewPlace};
use crate::features::windows::{self, BrowserWindow, WindowId};
use crate::ipc;

/// Per-window omnibox state held by `BrowserWindow` and dropped with it.
#[derive(Default)]
pub struct WindowOmnibox {
    // The page shows the omnibox for a new tab, which ⌘W closes.
    new_tab: Cell<bool>,
    // The Browser the page's omnibox asks for suggestions, from its query
    // until it stops.
    query: RefCell<Option<Browser>>,
}

impl WindowOmnibox {
    /// Whether the page shows the omnibox for a new tab.
    pub fn is_new_tab(&self) -> bool {
        self.new_tab.get()
    }

    fn set_new_tab(&self, shown: bool) {
        self.new_tab.set(shown);
    }

    fn replace_query(&self, browser: Browser) -> Option<Browser> {
        self.query.borrow_mut().replace(browser)
    }

    fn take_query(&self) -> Option<Browser> {
        self.query.borrow_mut().take()
    }

    fn asks(&self, browser: &Browser) -> bool {
        self.query.borrow().as_ref() == Some(browser)
    }

    /// Clears the kept query if it belonged to `browser`, without calling
    /// `stop_omnibox` (used when `browser` has already closed).
    pub fn browser_closed(&self, browser: &Browser) {
        if self.asks(browser) {
            self.take_query();
        }
    }
}

/// What the omnibox is for: a new tab, as the New Tab command opens it, one in
/// a row of its own, as the plus of a stack's strip does, or the active tab's
/// address, as Open Command Bar does.
#[derive(Clone, Copy, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(rename = "OmniboxTarget")]
pub enum Target {
    NewTab,
    NewRow,
    Current,
}

/// What the page asks suggestions for.
#[derive(Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "OmniboxQuery")]
pub struct Query {
    pub text: String,
    /// The caret, in UTF-16 units.
    pub cursor: usize,
    /// The search engine keyword the field is in, if it is in one.
    pub keyword: Option<String>,
    /// Do not complete inline: the user deleted or pasted.
    pub no_inline: bool,
    /// The field has just opened, not been edited.
    pub on_focus: bool,
}

/// How a suggestion opens: in the active tab, in a new one where new tabs go
/// (shown, or behind the active one), in a new one in a row of its own, for a
/// window laid out as a stack, in a new window, or by switching to the tab
/// that has its page.
#[derive(Clone, Copy, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(rename = "OpenDisposition")]
pub enum Disposition {
    Current,
    NewTab,
    NewRow,
    BackgroundTab,
    NewWindow,
    Switch,
}

/// How a bang opens: in the active tab, or in a new one, as a suggestion does.
#[derive(Clone, Copy, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum BangDisposition {
    Current,
    NewTab,
    NewRow,
    BackgroundTab,
}

/// Opens the omnibox of `window`'s page for `target`; and, if `toggles`,
/// closes it instead if that one is open, as the main menu's shortcuts do.
/// The page takes the keyboard from the tab for it.
pub fn show(window: &BrowserWindow, target: Target, toggles: bool) {
    let _ = window.page.web_view.focus();
    ipc::send_show_omnibox(window, target, toggles);
}

/// Chromium wants the address field, as a New Tab page given the keyboard
/// does, for `App::focus_location_bar`: the omnibox opens for it, as ⌘L
/// opens it. Not for the placeholder, which the page does not show, nor
/// over the omnibox for a new tab, nor in a Mini Wren, whose omnibox opens
/// only when the user asks for it.
pub fn focus_location_bar(state: &State, browser: &Browser) {
    let Some(window) = state
        .windows
        .of(browser)
        .filter(|window| window.is_front(browser) && !window.is_mini_wren())
    else {
        return;
    };
    if window.active_tab(state).is_none() || window.omnibox.is_new_tab() {
        return;
    }
    show(&window, Target::Current, false);
}

/// Makes sure the place of window `id` has a Browser for the omnibox to ask,
/// as one it has opened no tab in has none, then calls `done`: one with no
/// tab yet but its placeholder. Any Browser will do, so this asks for one,
/// not whether the place is empty (`browser_with_tabs`).
pub fn prepare(
    state: &Rc<State>,
    mt: MainThread,
    id: WindowId,
    done: impl FnOnce(Result<(), String>) + 'static,
) {
    let Some(window) = state.windows.get(id) else {
        return done(Err("The window is closing.".into()));
    };
    if window.browser().is_some() {
        return done(Ok(()));
    }
    match window.place() {
        Some(place) => windows::with_browser_of(state, mt, id, place, move |result| {
            done(result.map(drop));
        }),
        None => done(Err("The window is on no space.".into())),
    }
}

/// Notes which omnibox `window`'s page shows, if one, and counts one that
/// opens: ⌘W closes the one for a new tab rather than a tab.
pub fn shown(state: &State, window: &BrowserWindow, target: Option<Target>) {
    let new_tab = matches!(target, Some(Target::NewTab | Target::NewRow));
    window.omnibox.set_new_tab(new_tab);
    if target.is_some() {
        analytics::record(state, Event::OmniboxOpened { new_tab });
    }
}

/// A snapshot of Chromium's omnibox suggestions with page favicons already
/// resolved to icon IDs (excluding search-engine pictures).
pub struct SuggestionSnapshot {
    pub result: OmniboxResult,
    pub suggestions: Vec<SuggestionItem>,
}

/// One suggestion from `SuggestionSnapshot` together with its favicon icon ID.
pub struct SuggestionItem {
    /// Its place in Chromium's set, which choosing or deleting it names.
    pub index: usize,
    pub suggestion: Suggestion,
    pub favicon: Option<String>,
}

/// The active tab's editable address, or "" on a page whose URL is hidden
/// (such as the New Tab page).
pub fn location(browser: &Browser) -> String {
    match browser.location() {
        Ok(location) if location.show_url => location.edit,
        _ => String::new(),
    }
}

/// Reads Chromium's current omnibox suggestions for `browser`, attaching page
/// favicons (never search-engine pictures) as icon IDs, and leaving out the
/// pedals that would do nothing from `window`.
pub fn suggestions(
    state: &State,
    window: &BrowserWindow,
    browser: &Browser,
) -> Option<SuggestionSnapshot> {
    let omnibox = browser.omnibox().ok()?;
    let suggestions = omnibox
        .suggestions
        .into_iter()
        .enumerate()
        .filter(|(_, suggestion)| {
            suggestion.kind != SuggestionKind::AppPedal
                || pedals::action(state, window, &suggestion.pedal).is_some()
        })
        .map(|(index, suggestion)| {
            let favicon = has_favicon(suggestion.kind)
                .then(|| browser.suggestion_icon_png(index))
                .flatten()
                .map(|png| state.pages.icons.id(png));
            SuggestionItem {
                index,
                suggestion,
                favicon,
            }
        })
        .collect();
    Some(SuggestionSnapshot {
        result: omnibox.result,
        suggestions,
    })
}

/// Removes the suggestion at `index` of set `result` from history or a search
/// engine's record.
pub fn delete(browser: &Browser, result: OmniboxResult, index: usize) -> Result<(), String> {
    browser
        .delete_suggestion(result, index)
        .map_err(|error| error.to_string())
}

// Whether a suggestion's icon is its page's favicon. Wren Runtime gives a
// search's by the same call, but that is a picture the search engine sent, of a
// plant or a town, which in a list of favicons reads as a site's.
fn has_favicon(kind: SuggestionKind) -> bool {
    match kind {
        SuggestionKind::Url
        | SuggestionKind::History
        | SuggestionKind::Bookmark
        | SuggestionKind::OpenTab => true,
        SuggestionKind::Search
        | SuggestionKind::SearchHistory
        | SuggestionKind::Calculator
        | SuggestionKind::Clipboard
        | SuggestionKind::Pedal
        | SuggestionKind::AppPedal
        | SuggestionKind::Other => false,
    }
}

/// Asks `browser` for suggestions. It has some at once, and `changed` hears
/// of the rest as they arrive.
pub fn ask(window: &BrowserWindow, browser: &Browser, query: &Query) -> Result<(), String> {
    let mut flags = OmniboxFlags::empty();
    if query.no_inline {
        flags |= OmniboxFlags::NO_INLINE;
    }
    if query.on_focus {
        flags |= OmniboxFlags::ON_FOCUS;
    }
    browser
        .query_omnibox(&query.text, query.cursor, query.keyword.as_deref(), flags)
        .map_err(|error| error.to_string())?;
    if let Some(previous) = window.omnibox.replace_query(browser.clone())
        && previous != *browser
    {
        let _ = previous.stop_omnibox();
    }
    Ok(())
}

/// Chromium's suggestions changed: more arrived, or an icon. The page hears
/// of it only for the omnibox's query: once it stops, Chromium's list is
/// cleared, which is no news of the list the page shows as it closes.
pub fn changed(state: &State, window: &BrowserWindow, browser: &Browser) {
    if window.omnibox.asks(browser) {
        ipc::send_omnibox(state, window, browser);
    }
}

/// Opens the suggestion at `index` of the set `result`, counts it, then stops
/// the query, as Chrome reverts its field. One opened in the background
/// leaves the omnibox as it is.
///
/// One of Wren's own pedals runs instead (pedals.rs), whatever the
/// disposition, as it opens no page of its own.
pub fn open(
    state: &Rc<State>,
    mt: MainThread,
    window: &BrowserWindow,
    browser: &Browser,
    (result, index): (OmniboxResult, usize),
    disposition: Disposition,
) -> Result<(), String> {
    // Read before it opens, which may stop the query.
    let chosen = browser
        .omnibox()
        .ok()
        .filter(|omnibox| omnibox.result == result)
        .and_then(|omnibox| omnibox.suggestions.into_iter().nth(index));
    if let Some(pedal) = chosen
        .as_ref()
        .filter(|chosen| chosen.kind == SuggestionKind::AppPedal)
    {
        return run_pedal(state, mt, window, browser, &pedal.pedal);
    }
    let kind = chosen.map_or(OmniboxPick::Other, |chosen| chosen.kind.into());
    let opens_in = match disposition {
        Disposition::Current => OpensIn::CurrentTab,
        Disposition::NewTab | Disposition::NewRow => OpensIn::NewTab,
        Disposition::BackgroundTab => OpensIn::BackgroundTab,
        Disposition::NewWindow => OpensIn::NewWindow,
        Disposition::Switch => OpensIn::OpenTab,
    };
    let new_place = tabs::place_of_new(state, browser);
    let open_as = |disposition| {
        browser
            .open_suggestion(result, index, disposition, None)
            .map(drop)
    };
    let open_new = |disposition, place| {
        tabs::open_new_with(state, mt, browser, place, |at| {
            browser.open_suggestion(result, index, disposition, Some(at))
        })
    };
    let opened = match disposition {
        Disposition::Current if replaces_page(state, window) => {
            open_as(OpenDisposition::ReplacePage)
        }
        Disposition::Current => open_as(OpenDisposition::CurrentTab),
        Disposition::NewTab => open_new(OpenDisposition::NewTab, new_place),
        Disposition::NewRow => open_new(OpenDisposition::NewTab, NewPlace::TOP),
        Disposition::BackgroundTab => open_new(OpenDisposition::BackgroundTab, new_place),
        Disposition::NewWindow => open_as(OpenDisposition::NewWindow),
        Disposition::Switch => open_as(OpenDisposition::SwitchToTab),
    };
    if opened.is_ok() {
        analytics::record(state, Event::OmniboxChose { kind, opens_in });
    }
    if matches!(disposition, Disposition::BackgroundTab) {
        return opened.map_err(|error| error.to_string());
    }
    let _ = stop_query(window, browser);
    opened.map_err(|error| error.to_string())?;
    // A new tab gets it as it arrives in its element
    // (`tabs::input::active_page_moved`), and a new window as it is shown.
    if !matches!(disposition, Disposition::NewWindow) {
        give_page_keyboard(state, window, browser);
    }
    Ok(())
}

// Runs one of Wren's own pedals, counts it, and ends the query first, as
// `open` does once a suggestion opens.
fn run_pedal(
    state: &Rc<State>,
    mt: MainThread,
    window: &BrowserWindow,
    browser: &Browser,
    id: &str,
) -> Result<(), String> {
    // The list the page drew may be older than what there is to act on.
    let action = pedals::action(state, window, id).ok_or("That pedal does nothing here.")?;
    analytics::record(
        state,
        Event::OmniboxChose {
            kind: OmniboxPick::Pedal,
            opens_in: OpensIn::Nowhere,
        },
    );
    let _ = stop_query(window, browser);
    give_page_keyboard(state, window, browser);
    pedals::run(state, mt, browser, action);
    Ok(())
}

/// Opens a bang's address, which no suggestion of Chromium's names, as `open`
/// opens a suggestion. Only a web address: the page takes it from a list it
/// loaded.
pub fn open_bang(
    state: &State,
    mt: MainThread,
    window: &BrowserWindow,
    browser: &Browser,
    url: &str,
    disposition: BangDisposition,
) -> Result<(), String> {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("Only a web address opens.".into());
    }
    let opens_in = match disposition {
        BangDisposition::Current => OpensIn::CurrentTab,
        BangDisposition::NewTab | BangDisposition::NewRow => OpensIn::NewTab,
        BangDisposition::BackgroundTab => OpensIn::BackgroundTab,
    };
    let open_new = |place, activate| {
        tabs::open_new(state, mt, browser, url, place, activate).map_err(|error| error.to_string())
    };
    let new_place = tabs::place_of_new(state, browser);
    let opened = match disposition {
        BangDisposition::Current => {
            let tab = browser
                .active_tab()
                .ok_or_else(|| "There is no tab to open it in.".to_owned())?;
            if replaces_page(state, window) {
                tab.replace_page(url).map_err(|error| error.to_string())
            } else {
                tab.navigate(url).map_err(|error| error.to_string())
            }
        }
        BangDisposition::BackgroundTab => open_new(new_place, false),
        BangDisposition::NewRow => open_new(NewPlace::TOP, true),
        BangDisposition::NewTab => open_new(new_place, true),
    };
    if opened.is_ok() {
        analytics::record(
            state,
            Event::OmniboxChose {
                kind: OmniboxPick::Bang,
                opens_in,
            },
        );
    }
    if matches!(disposition, BangDisposition::BackgroundTab) {
        return opened;
    }
    let _ = stop_query(window, browser);
    opened?;
    give_page_keyboard(state, window, browser);
    Ok(())
}

/// The page's omnibox closed: the query stops, and the active tab's page has
/// the keyboard back.
pub fn closed(state: &State, window: &BrowserWindow, browser: &Browser) -> Result<(), String> {
    window.omnibox.set_new_tab(false);
    stop_query(window, browser).map_err(|error| error.to_string())?;
    tabs::input::give_back_keyboard(state, browser);
    Ok(())
}

/// Stops the query of the Browser the page's omnibox asks, if it asks one:
/// the window is leaving that Browser for another space's, and the page
/// closes its omnibox as it does.
pub fn stop(window: &BrowserWindow) {
    window.omnibox.set_new_tab(false);
    if let Some(browser) = window.omnibox.take_query() {
        let _ = browser.stop_omnibox();
    }
}

/// Resets per-window omnibox state when the window's UI page crashes or reloads.
pub fn page_gone(window: &BrowserWindow) {
    stop(window);
}

// Whether what opens in the active tab takes the place of its page in the
// tab's history. A New Tab page that is not drawn as one gives its place up, as
// it is no page for Back to return to: a Mini Wren's, drawn as the omnibox
// alone, and a Browser's placeholder, drawn as the empty space.
fn replaces_page(state: &State, window: &BrowserWindow) -> bool {
    window.is_empty_mini_wren() || window.active_tab(state).is_none()
}

// The active tab's page has the keyboard once what was chosen opens. Not a
// Mini Wren's drawn as the omnibox alone: its page is not shown, and the
// omnibox stays for another choice. The page gets the keyboard once it
// is shown (`mini_wren::follow_new_tab_page`).
fn give_page_keyboard(state: &State, window: &BrowserWindow, browser: &Browser) {
    if !window.is_empty_mini_wren() {
        tabs::input::give_back_keyboard(state, browser);
    }
}

// Stops the omnibox's query, which clears Chromium's suggestions; the page
// hears nothing of it.
fn stop_query(window: &BrowserWindow, browser: &Browser) -> Result<(), wren::Error> {
    if let Some(previous) = window.omnibox.take_query()
        && previous != *browser
    {
        let _ = previous.stop_omnibox();
    }
    browser.stop_omnibox()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_page_has_a_favicon() {
        for page in [
            SuggestionKind::Url,
            SuggestionKind::History,
            SuggestionKind::Bookmark,
            SuggestionKind::OpenTab,
        ] {
            assert!(has_favicon(page));
        }
        for other in [
            SuggestionKind::Search,
            SuggestionKind::SearchHistory,
            SuggestionKind::Calculator,
            SuggestionKind::Clipboard,
            SuggestionKind::Pedal,
            SuggestionKind::AppPedal,
            SuggestionKind::Other,
        ] {
            assert!(!has_favicon(other));
        }
    }
}
