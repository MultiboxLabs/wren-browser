// The omnibox's calls and messages: the page draws the field and the list
// (components/omnibox/), and omnibox.rs does what is asked.

use serde::Serialize;
use ts_rs::TS;
use wren::{Browser, MainThread, OmniboxResult, SuggestionKind, WebView};

use super::contract::{contract, on, on_later, send};
use super::{WindowRef, with_browser, with_window};
use crate::app::State;
use crate::features::omnibox::{self, BangDisposition, Disposition, Query, Target};
use crate::features::windows::BrowserWindow;

contract! {
    /// The active tab's address to edit, or "" on a page with none to show (the
    /// New Tab page).
    call GetLocation = "omnibox.location" {} -> String;
    /// Asks for suggestions, answered with those Chromium has at once (null
    /// without a Browser); `onSuggestions` brings the rest.
    call Ask = "omnibox.query" { query: Query } -> Option<Suggestions>;
    /// More of Chromium's suggestions for the query, or an icon of one.
    /// Nothing is heard once the omnibox stops.
    event SuggestionsChanged = "omnibox.suggestions" (Suggestions);
    /// Opens a suggestion as Chrome does, so history and search engines learn
    /// from it, and ends the query.
    call Open = "omnibox.open" { result: String, index: usize, disposition: Disposition } -> ();
    /// Opens a bang's address, ending the query as `open` does, unless it opens
    /// behind the active tab.
    call Navigate = "omnibox.navigate" { url: String, disposition: BangDisposition } -> ();
    /// Removes a suggestion from history or a search engine's record, as
    /// Chrome's X does; `onSuggestions` brings the list without it.
    call Delete = "omnibox.delete" { result: String, index: usize } -> ();
    /// Ends the query, and gives the active tab's page the keyboard back.
    call Close = "omnibox.close" {} -> ();
    /// Makes sure the window's space has a Browser to ask, making it one with
    /// no tab yet; settled once it has.
    call Prepare = "omnibox.prepare" {} -> ();
    /// Which omnibox the page shows, if one: ⌘W closes the one for a new tab
    /// rather than a tab.
    call Shown = "omnibox.shown" { target: Option<Target> } -> ();
    /// The app closes the omnibox: ⌘W with the one for a new tab open.
    event Hide = "omnibox.hide" (());
    /// The omnibox for `target`, asked for from the main menu.
    event Show = "omnibox.show" (ShowOmnibox);
}

/// The omnibox to open.
#[derive(Serialize, TS)]
#[ts(rename = "OmniboxShow")]
pub struct ShowOmnibox {
    target: Target,
    /// Closes it instead if that one is open.
    toggles: bool,
}

/// Chromium's suggestions for the text the page last asked about.
#[derive(Serialize, TS)]
pub struct Suggestions {
    /// The set they are, which choosing one names, so a click as the list
    /// changes opens nothing else; as text: a u64, which a JS number cannot
    /// hold.
    result: String,
    suggestions: Vec<Suggestion>,
}

/// A suggestion as the page draws it, its text as Chromium's list has it.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Suggestion {
    kind: Kind,
    /// Return opens it; its inline completion follows the caret.
    is_default: bool,
    /// `omnibox.delete` removes it from history, or a search engine's record.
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
    /// For the default: the text to add after the caret, selected; "" for
    /// none.
    inline: String,
    /// The keyword Tab enters keyword mode with ("youtube.com"), and its chip's
    /// name ("YouTube"); "" for none.
    keyword: String,
    keyword_name: String,
    /// The icon ID (`iconUrl`) of its page's favicon, once Chromium has it. A
    /// search has none.
    icon: Option<String>,
}

/// What a suggestion is, as Chromium sorts them; each without a favicon draws
/// its own icon.
#[derive(Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(rename = "SuggestionKind")]
pub enum Kind {
    Search,
    SearchHistory,
    Url,
    History,
    Bookmark,
    OpenTab,
    Calculator,
    Clipboard,
    Other,
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    on_later(
        web_view,
        window,
        move |page, _: Prepare, answer| match page.state() {
            Ok(state) => omnibox::prepare(&state, mt, page.id, |prepared| answer.give(prepared)),
            Err(error) => answer.give(Err(error.into())),
        },
    );

    on(web_view, window, |page, now: Shown| {
        with_window(page, |window| {
            omnibox::shown(&*page.state()?, window, now.target);
            Ok(())
        })
    });

    on(web_view, window, |page, _: GetLocation| {
        with_browser(page, |_, browser| {
            Ok(match browser.location() {
                Ok(location) if location.show_url => location.edit,
                _ => String::new(),
            })
        })
    });

    on(web_view, window, |page, ask: Ask| {
        with_browser(page, |window, browser| {
            omnibox::ask(window, browser, &ask.query)?;
            Ok(suggestions(&*page.state()?, browser))
        })
    });

    on(web_view, window, move |page, open: Open| {
        with_browser(page, |window, browser| {
            let chosen = (set_of(&open.result)?, open.index);
            omnibox::open(
                &*page.state()?,
                mt,
                window,
                browser,
                chosen,
                open.disposition,
            )
        })
    });

    on(web_view, window, move |page, bang: Navigate| {
        with_browser(page, |window, browser| {
            omnibox::open_bang(
                &*page.state()?,
                mt,
                window,
                browser,
                &bang.url,
                bang.disposition,
            )
        })
    });

    on(web_view, window, |page, chosen: Delete| {
        with_browser(page, |_, browser| {
            browser
                .delete_suggestion(set_of(&chosen.result)?, chosen.index)
                .map_err(|error| error.to_string())
        })
    });

    on(web_view, window, |page, _: Close| {
        with_browser(page, |window, browser| {
            omnibox::closed(&*page.state()?, window, browser)
        })
    });
}

// The set of suggestions the page names (`Suggestions::result`).
fn set_of(result: &str) -> Result<OmniboxResult, String> {
    result
        .parse()
        .map_err(|_| "There is no such set of suggestions.".into())
}

/// Tells the page Chromium's suggestions changed.
pub fn send_omnibox(state: &State, window: &BrowserWindow, browser: &Browser) {
    if let Some(suggestions) = suggestions(state, browser) {
        send::<SuggestionsChanged>(&window.page.web_view, &suggestions);
    }
}

/// Tells the page to open the omnibox for `target`; and, if `toggles`, to
/// close it instead if that one is open.
pub fn send_show_omnibox(window: &BrowserWindow, target: Target, toggles: bool) {
    send::<Show>(&window.page.web_view, &ShowOmnibox { target, toggles });
}

/// Tells the page to close the omnibox, as a press outside it does.
pub fn send_close_omnibox(window: &BrowserWindow) {
    send::<Hide>(&window.page.web_view, &());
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
            icon: has_favicon(suggestion.kind)
                .then(|| browser.suggestion_icon_png(index))
                .flatten()
                .map(|png| app.pages.icons.id(png)),
        })
        .collect();
    Some(Suggestions {
        result: omnibox.result.to_string(),
        suggestions,
    })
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

fn kind(kind: SuggestionKind) -> Kind {
    match kind {
        SuggestionKind::Search => Kind::Search,
        SuggestionKind::SearchHistory => Kind::SearchHistory,
        SuggestionKind::Url => Kind::Url,
        SuggestionKind::History => Kind::History,
        SuggestionKind::Bookmark => Kind::Bookmark,
        SuggestionKind::OpenTab => Kind::OpenTab,
        SuggestionKind::Calculator => Kind::Calculator,
        SuggestionKind::Clipboard => Kind::Clipboard,
        // Pedals are off unless the app turns them on, and Wren doesn't.
        SuggestionKind::Pedal | SuggestionKind::AppPedal | SuggestionKind::Other => Kind::Other,
    }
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
        assert_eq!(open.result, "123456789012345");
        assert_eq!(open.index, 2);
        assert!(matches!(open.disposition, Disposition::BackgroundTab));

        let nav: Navigate = serde_json::from_value(json!({
            "url": "https://github.com",
            "disposition": "new-tab"
        }))
        .unwrap();
        assert!(matches!(nav.disposition, BangDisposition::NewTab));
    }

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
            SuggestionKind::Other,
        ] {
            assert!(!has_favicon(other));
        }
    }

    #[test]
    fn omnibox_target_round_trips_and_suggestions_serialize_camel_case() {
        let new_tab: Target = serde_json::from_value(json!("new-tab")).unwrap();
        assert_eq!(serde_json::to_value(new_tab).unwrap(), json!("new-tab"));
        let new_row: Target = serde_json::from_value(json!("new-row")).unwrap();
        assert_eq!(serde_json::to_value(new_row).unwrap(), json!("new-row"));
        let current: Target = serde_json::from_value(json!("current")).unwrap();
        assert_eq!(serde_json::to_value(current).unwrap(), json!("current"));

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

        assert_eq!(kind(SuggestionKind::Search), Kind::Search);
        assert_eq!(kind(SuggestionKind::SearchHistory), Kind::SearchHistory);
        assert_eq!(kind(SuggestionKind::Calculator), Kind::Calculator);
        assert_eq!(kind(SuggestionKind::Clipboard), Kind::Clipboard);
    }
}
