// The omnibox: Chromium's suggestions for what is typed in the page's field,
// and opening one as Chrome does, so history and search engines learn from
// it. The page draws the field and the list (pages/ui/omnibox.tsx); the main
// menu asks it to open (`send_show_omnibox`).

use serde::{Deserialize, Serialize};
use wren::{
    Browser, MainThread, OmniboxFlags, OmniboxResult, OpenDisposition, SuggestionKind, WebView,
};

use super::{WindowRef, failed, give_back_keyboard, with_browser, with_window};
use crate::analytics::{Event, OmniboxPick, OpensIn};
use crate::app::State;
use crate::tabs::{self, NewPlace};
use crate::windows::{self, BrowserWindow};

/// What the page asks suggestions for.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Query {
    text: String,
    /// The caret, in UTF-16 units.
    cursor: usize,
    /// The search engine keyword the field is in, if it is in one.
    keyword: Option<String>,
    /// Do not complete inline: the user deleted or pasted.
    no_inline: bool,
    /// The field has just opened, not been edited.
    on_focus: bool,
}

/// A suggestion the page chose, in the set it was read from.
#[derive(Deserialize)]
struct Chosen {
    /// `Suggestions::result`.
    result: String,
    index: usize,
}

impl Chosen {
    fn result(&self) -> Result<OmniboxResult, String> {
        self.result
            .parse()
            .map_err(|_| "There is no such set of suggestions.".into())
    }
}

/// A suggestion to open, and how.
#[derive(Deserialize)]
struct Open {
    #[serde(flatten)]
    chosen: Chosen,
    disposition: Disposition,
}

/// How a suggestion opens: in the active tab, in a new one where new tabs go
/// (shown, or behind the active one), in a new one in a row of its own, for a
/// window laid out as a stack, in a new window, or by switching to the tab
/// that has its page.
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum Disposition {
    Current,
    NewTab,
    NewRow,
    BackgroundTab,
    NewWindow,
    Switch,
}

/// An address to open, which no suggestion of Chromium's names: a bang's.
#[derive(Deserialize)]
struct Navigate {
    url: String,
    disposition: BangDisposition,
}

/// How a bang opens: in the active tab, or in a new one, as a suggestion does.
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum BangDisposition {
    Current,
    NewTab,
    NewRow,
    BackgroundTab,
}

/// What the omnibox is for: a new tab, as the New Tab command opens it, one in
/// a row of its own, as the plus of a stack's strip does, or the active tab's
/// address, as Open Command Bar does.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OmniboxTarget {
    NewTab,
    NewRow,
    Current,
}

/// Chromium's suggestions for the text the page last asked about.
#[derive(Serialize)]
pub struct Suggestions {
    /// The set they are, as text: a u64, which a JS number cannot hold.
    result: String,
    suggestions: Vec<Suggestion>,
}

/// A suggestion as the page draws it, its text as Chromium's list has it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Suggestion {
    kind: &'static str,
    /// Return opens it; its inline completion follows the caret.
    is_default: bool,
    /// `omnibox.delete` removes it.
    deletable: bool,
    /// Its page is open in a tab, which it can switch to.
    has_tab: bool,
    /// The description goes first: an answer to a search.
    swap: bool,
    /// The main line: "youtube.com", "weather paris".
    contents: String,
    /// The second part: the page's title, "Google Search".
    description: String,
    /// What the field shows while it is selected.
    fill: String,
    /// For the default: the text to add after the caret, selected.
    inline: String,
    /// The keyword Tab enters keyword mode with, and its chip's name.
    keyword: String,
    keyword_name: String,
    /// Its page's favicon's icon ID, if it has one yet.
    icon: Option<String>,
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    // Makes sure the window's place has a Browser for the omnibox to ask,
    // as one it has opened no tab in has none: one with no tab yet but its
    // placeholder. Answers once it is there. Any Browser will do, so this
    // asks for one, not whether the place is empty (`browser_with_tabs`).
    let weak = window.clone();
    let _ = web_view.handle_call("omnibox.prepare", move |call| {
        // The window's place, if it has no Browser.
        let without = with_window(&weak, |window| match (window.browser(), window.place()) {
            (Some(_), _) => Ok(None),
            (None, Some(place)) => Ok(Some(place)),
            (None, None) => Err("The window is on no space.".to_owned()),
        });
        match (without, weak.state()) {
            (Ok(None), _) => {
                let _ = call.answer(&());
            }
            // A Browser that is not made drops the call, which fails it.
            (Ok(Some(place)), Ok(state)) => {
                windows::open_browser(&state, mt, weak.id, place, move || {
                    let _ = call.answer(&());
                });
            }
            (Err(error), _) => {
                let _ = call.fail(&error);
            }
            (_, Err(error)) => {
                let _ = call.fail(error);
            }
        }
    });

    // Which omnibox the page shows, if one: ⌘W closes the one for a new tab
    // rather than a tab.
    let weak = window.clone();
    let _ = web_view.handle("omnibox.shown", move |shown: Option<OmniboxTarget>| {
        with_window(&weak, |window| {
            let new_tab = matches!(shown, Some(OmniboxTarget::NewTab | OmniboxTarget::NewRow));
            window.set_new_tab_omnibox(new_tab);
            if shown.is_some() {
                weak.state()?
                    .analytics
                    .record(Event::OmniboxOpened { new_tab });
            }
            Ok(())
        })
    });

    // The active tab's address as the field shows it to be edited, or ""
    // on a page with none to show (the New Tab page).
    let weak = window.clone();
    let _ = web_view.handle("omnibox.location", move |()| {
        with_browser(&weak, |_, browser| {
            Ok(match browser.location() {
                Ok(location) if location.show_url => location.edit,
                _ => String::new(),
            })
        })
    });

    // Asks for suggestions, and answers with those Chromium has at once;
    // "omnibox.suggestions" brings the rest as they arrive.
    let weak = window.clone();
    let _ = web_view.handle("omnibox.query", move |query: Query| {
        with_browser(&weak, |window, browser| {
            let mut flags = OmniboxFlags::empty();
            if query.no_inline {
                flags |= OmniboxFlags::NO_INLINE;
            }
            if query.on_focus {
                flags |= OmniboxFlags::ON_FOCUS;
            }
            browser
                .query_omnibox(&query.text, query.cursor, query.keyword.as_deref(), flags)
                .map_err(failed)?;
            window.set_omnibox_query(browser.clone());
            let state = weak.state()?;
            Ok(suggestions(&state, browser))
        })
    });

    // Opens a suggestion, then stops the query, as Chrome reverts its field.
    // One opened in the background leaves the omnibox as it is.
    let weak = window.clone();
    let _ = web_view.handle("omnibox.open", move |open: Open| {
        with_browser(&weak, |window, browser| {
            let (result, index) = (open.chosen.result()?, open.chosen.index);
            // Read before it opens, which may stop the query.
            let kind = browser
                .omnibox()
                .ok()
                .and_then(|omnibox| {
                    omnibox
                        .suggestions
                        .get(index)
                        .map(|suggestion| suggestion.kind.into())
                })
                .unwrap_or(OmniboxPick::Other);
            let opens_in = match open.disposition {
                Disposition::Current => OpensIn::CurrentTab,
                Disposition::NewTab | Disposition::NewRow => OpensIn::NewTab,
                Disposition::BackgroundTab => OpensIn::BackgroundTab,
                Disposition::NewWindow => OpensIn::NewWindow,
                Disposition::Switch => OpensIn::OpenTab,
            };
            let state = weak.state()?;
            let new_place = tabs::place_of_new(&state, browser);
            let open_as = |disposition| {
                browser
                    .open_suggestion(result, index, disposition, None)
                    .map(drop)
            };
            let open_new = |disposition, place| {
                open_in_new_tab(&state, mt, browser, result, index, disposition, place)
            };
            // TODO(Wren Runtime): in a Mini Wren on the New Tab page, open this,
            // and a bang's address below, in the New Tab page's place in the
            // tab's history, once it can (0.9.0). Until then Back there returns
            // to the omnibox.
            let opened = match open.disposition {
                Disposition::Current => open_as(OpenDisposition::CurrentTab),
                Disposition::NewTab => open_new(OpenDisposition::NewTab, new_place),
                Disposition::NewRow => open_new(OpenDisposition::NewTab, NewPlace::TOP),
                Disposition::BackgroundTab => open_new(OpenDisposition::BackgroundTab, new_place),
                Disposition::NewWindow => open_as(OpenDisposition::NewWindow),
                Disposition::Switch => open_as(OpenDisposition::SwitchToTab),
            };
            if opened.is_ok() {
                let chose = Event::OmniboxChose { kind, opens_in };
                state.analytics.record(chose);
            }
            if matches!(open.disposition, Disposition::BackgroundTab) {
                return opened.map_err(failed);
            }
            let _ = stop(window, browser);
            opened.map_err(failed)?;
            // A new tab gets it as it arrives in its element (App::changed),
            // and a new window as it is shown.
            if !matches!(open.disposition, Disposition::NewWindow) {
                give_page_keyboard(&state, window, browser);
            }
            Ok(())
        })
    });

    // Opens a bang's address, as `omnibox.open` opens a suggestion. Only a web
    // address: the page takes it from a list it loaded.
    let weak = window.clone();
    let _ = web_view.handle("omnibox.navigate", move |navigate: Navigate| {
        with_browser(&weak, |window, browser| {
            let Navigate { url, disposition } = navigate;
            if !(url.starts_with("https://") || url.starts_with("http://")) {
                return Err("Only a web address opens.".into());
            }
            let opens_in = match disposition {
                BangDisposition::Current => OpensIn::CurrentTab,
                BangDisposition::NewTab | BangDisposition::NewRow => OpensIn::NewTab,
                BangDisposition::BackgroundTab => OpensIn::BackgroundTab,
            };
            let kind = OmniboxPick::Bang;
            let state = weak.state()?;
            state
                .analytics
                .record(Event::OmniboxChose { kind, opens_in });
            let open_new = |place, activate| {
                tabs::open_new(&state, mt, browser, &url, place, activate).map_err(failed)
            };
            let new_place = tabs::place_of_new(&state, browser);
            if matches!(disposition, BangDisposition::BackgroundTab) {
                return open_new(new_place, false);
            }
            let _ = stop(window, browser);
            match disposition {
                BangDisposition::Current => {
                    let tab = browser
                        .active_tab()
                        .ok_or("There is no tab to open it in.")?;
                    tab.navigate(&url).map_err(failed)?;
                }
                BangDisposition::NewRow => open_new(NewPlace::TOP, true)?,
                _ => open_new(new_place, true)?,
            }
            give_page_keyboard(&state, window, browser);
            Ok(())
        })
    });

    // Removes a suggestion from history or a search engine's record, as
    // Chrome's X does; "omnibox.suggestions" brings the list without it.
    let weak = window.clone();
    let _ = web_view.handle("omnibox.delete", move |chosen: Chosen| {
        with_browser(&weak, |_, browser| {
            browser
                .delete_suggestion(chosen.result()?, chosen.index)
                .map_err(failed)
        })
    });

    // Stops the query, and gives the active tab's page the keyboard back.
    let weak = window.clone();
    let _ = web_view.handle("omnibox.close", move |()| {
        with_browser(&weak, |window, browser| {
            stop(window, browser).map_err(failed)?;
            let state = weak.state()?;
            give_back_keyboard(&state, browser);
            Ok(())
        })
    });
}

/// Tells the page Chromium's suggestions changed: more arrived, or an icon.
/// Only for the omnibox's query: once it stops, Chromium's list is cleared,
/// which is no news of the list the page shows as it closes.
pub fn send_omnibox(state: &State, window: &BrowserWindow, browser: &Browser) {
    if !window.asks_omnibox(browser) {
        return;
    }
    if let Some(suggestions) = suggestions(state, browser) {
        let _ = window
            .page
            .web_view
            .send("omnibox.suggestions", &suggestions);
    }
}

/// Tells the page to open the omnibox for `target`; and, if `toggles`, to
/// close it instead if that one is open, as the main menu's shortcuts do.
/// The page takes the keyboard from the tab for it.
pub fn send_show_omnibox(window: &BrowserWindow, target: OmniboxTarget, toggles: bool) {
    #[derive(Serialize)]
    struct Show {
        target: OmniboxTarget,
        toggles: bool,
    }
    let _ = window.page.web_view.focus();
    let _ = window
        .page
        .web_view
        .send("omnibox.show", &Show { target, toggles });
}

/// Tells the page to close the omnibox, as a press outside it does.
pub fn send_close_omnibox(window: &BrowserWindow) {
    let _ = window.page.web_view.send("omnibox.hide", &());
}

/// Stops the query of the Browser the page's omnibox asks, if it asks one:
/// the window is leaving that Browser for another space's, and the page
/// closes its omnibox as it does.
pub fn stop_omnibox(window: &BrowserWindow) {
    if let Some(browser) = window.take_omnibox_query() {
        let _ = browser.stop_omnibox();
    }
}

// The active tab's page has the keyboard once what was chosen opens. Not a
// Mini Wren's drawn as the omnibox alone: its page is not shown, and the
// omnibox stays for another choice. The page gets the keyboard once it
// is shown (`mini_wren::follow_new_tab_page`).
fn give_page_keyboard(state: &State, window: &BrowserWindow, browser: &Browser) {
    if !window.is_on_new_tab_page() {
        give_back_keyboard(state, browser);
    }
}

// Stops the omnibox's query, which clears Chromium's suggestions; the page
// hears nothing of it.
fn stop(window: &BrowserWindow, browser: &Browser) -> Result<(), wren::Error> {
    window.take_omnibox_query();
    browser.stop_omnibox()
}

// A new tab goes to `place`, where Chromium's would not: it is the one opening
// the suggestion added.
// TODO(Wren Runtime): have Wren Runtime place the tab or name it, once it can
// (0.9.0), and stop comparing the Browser's tabs.
fn open_in_new_tab(
    state: &State,
    mt: MainThread,
    browser: &Browser,
    result: OmniboxResult,
    index: usize,
    disposition: OpenDisposition,
    place: NewPlace,
) -> Result<(), wren::Error> {
    let before = tabs::all(browser);
    browser.open_suggestion(result, index, disposition, None)?;
    match tabs::all(browser)
        .into_iter()
        .find(|tab| !before.contains(tab))
    {
        Some(tab) => tabs::put_new(state, mt, browser, tab, place),
        None => Ok(()),
    }
}

fn suggestions(app: &State, browser: &Browser) -> Option<Suggestions> {
    let omnibox = browser.omnibox().ok()?;
    let suggestions = omnibox
        .suggestions
        .into_iter()
        .enumerate()
        .map(|(index, suggestion)| Suggestion {
            kind: kind(suggestion.kind),
            is_default: suggestion.is_default,
            deletable: suggestion.deletable,
            has_tab: suggestion.has_tab,
            swap: suggestion.swap_contents_and_description,
            contents: suggestion.contents,
            description: suggestion.description,
            fill: suggestion.fill,
            inline: suggestion.inline_completion,
            keyword: suggestion.keyword,
            keyword_name: suggestion.keyword_name,
            icon: browser
                .suggestion_icon_png(index)
                .map(|png| app.pages.icons.id(png)),
        })
        .collect();
    Some(Suggestions {
        result: omnibox.result.to_string(),
        suggestions,
    })
}

fn kind(kind: SuggestionKind) -> &'static str {
    match kind {
        SuggestionKind::Search => "search",
        SuggestionKind::SearchHistory => "search-history",
        SuggestionKind::Url => "url",
        SuggestionKind::History => "history",
        SuggestionKind::Bookmark => "bookmark",
        SuggestionKind::OpenTab => "open-tab",
        SuggestionKind::Calculator => "calculator",
        SuggestionKind::Clipboard => "clipboard",
        // Pedals are off unless the app turns them on, and Wren doesn't.
        SuggestionKind::Pedal | SuggestionKind::AppPedal | SuggestionKind::Other => "other",
    }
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
    if window.active_tab(state).is_none() || window.has_new_tab_omnibox() {
        return;
    }
    send_show_omnibox(&window, OmniboxTarget::Current, false);
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn omnibox_requests_deserialize_camel_and_kebab_case() {
        let query: Query = serde_json::from_value(json!({
            "text": "wren",
            "cursor": 4,
            "keyword": null,
            "noInline": true,
            "onFocus": false
        }))
        .unwrap();
        assert_eq!(query.text, "wren");
        assert_eq!(query.cursor, 4);
        assert_eq!(query.keyword, None);
        assert!(query.no_inline);
        assert!(!query.on_focus);

        let open: Open = serde_json::from_value(json!({
            "result": "123456789012345",
            "index": 2,
            "disposition": "background-tab"
        }))
        .unwrap();
        assert_eq!(open.chosen.result, "123456789012345");
        assert_eq!(open.chosen.index, 2);
        assert!(matches!(open.disposition, Disposition::BackgroundTab));

        let nav: Navigate = serde_json::from_value(json!({
            "url": "https://github.com",
            "disposition": "new-tab"
        }))
        .unwrap();
        assert!(matches!(nav.disposition, BangDisposition::NewTab));
    }

    #[test]
    fn omnibox_target_round_trips_and_suggestions_serialize_camel_case() {
        let new_tab: OmniboxTarget = serde_json::from_value(json!("new-tab")).unwrap();
        assert_eq!(serde_json::to_value(&new_tab).unwrap(), json!("new-tab"));
        let new_row: OmniboxTarget = serde_json::from_value(json!("new-row")).unwrap();
        assert_eq!(serde_json::to_value(&new_row).unwrap(), json!("new-row"));
        let current: OmniboxTarget = serde_json::from_value(json!("current")).unwrap();
        assert_eq!(serde_json::to_value(&current).unwrap(), json!("current"));

        let out = Suggestions {
            result: "42".into(),
            suggestions: vec![Suggestion {
                kind: kind(SuggestionKind::OpenTab),
                is_default: true,
                deletable: false,
                has_tab: true,
                swap: false,
                contents: "wrenbrowser.com".into(),
                description: "Wren".into(),
                fill: "https://wrenbrowser.com".into(),
                inline: "".into(),
                keyword: "".into(),
                keyword_name: "".into(),
                icon: Some("ic-1".into()),
            }],
        };
        assert_eq!(
            serde_json::to_value(&out).unwrap(),
            json!({
                "result": "42",
                "suggestions": [{
                    "kind": "open-tab",
                    "isDefault": true,
                    "deletable": false,
                    "hasTab": true,
                    "swap": false,
                    "contents": "wrenbrowser.com",
                    "description": "Wren",
                    "fill": "https://wrenbrowser.com",
                    "inline": "",
                    "keyword": "",
                    "keywordName": "",
                    "icon": "ic-1"
                }]
            })
        );

        assert_eq!(kind(SuggestionKind::Search), "search");
        assert_eq!(kind(SuggestionKind::SearchHistory), "search-history");
        assert_eq!(kind(SuggestionKind::Calculator), "calculator");
        assert_eq!(kind(SuggestionKind::Clipboard), "clipboard");
    }
}
