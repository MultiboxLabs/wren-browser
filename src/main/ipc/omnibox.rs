// The omnibox's calls and messages: the page draws the field and the list
// (components/omnibox/), and omnibox.rs does what is asked.
// src/renderer/ipc/omnibox.ts is the page's side.

use serde::{Deserialize, Serialize};
use wren::{Browser, MainThread, OmniboxResult, SuggestionKind, WebView};

use super::{WindowRef, asked, failed, with_browser, with_window};
use crate::app::State;
use crate::omnibox::{self, BangDisposition, Disposition, Query, Target};
use crate::windows::BrowserWindow;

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

/// An address to open, which no suggestion of Chromium's names: a bang's.
#[derive(Deserialize)]
struct Navigate {
    url: String,
    disposition: BangDisposition,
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
    // Asked before the omnibox opens, and answered once the window's place has
    // a Browser for it to ask. One that is not made drops the call, which
    // fails it.
    let weak = window.clone();
    let _ = web_view.handle_call("omnibox.prepare", move |call| {
        let Some(((), state, call)) = asked(&weak, call) else {
            return;
        };
        omnibox::prepare(&state, mt, weak.id, move |prepared| {
            let _ = match prepared {
                Ok(()) => call.answer(&()),
                Err(error) => call.fail(&error),
            };
        });
    });

    // Which omnibox the page shows, if one.
    let weak = window.clone();
    let _ = web_view.handle("omnibox.shown", move |target: Option<Target>| {
        with_window(&weak, |window| {
            omnibox::shown(&*weak.state()?, window, target);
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
            omnibox::ask(window, browser, &query)?;
            let state = weak.state()?;
            Ok(suggestions(&state, browser))
        })
    });

    let weak = window.clone();
    let _ = web_view.handle("omnibox.open", move |open: Open| {
        with_browser(&weak, |window, browser| {
            let chosen = (open.chosen.result()?, open.chosen.index);
            let state = weak.state()?;
            omnibox::open(&state, mt, window, browser, chosen, open.disposition)
        })
    });

    let weak = window.clone();
    let _ = web_view.handle("omnibox.navigate", move |bang: Navigate| {
        with_browser(&weak, |window, browser| {
            let state = weak.state()?;
            omnibox::open_bang(&state, mt, window, browser, &bang.url, bang.disposition)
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

    let weak = window.clone();
    let _ = web_view.handle("omnibox.close", move |()| {
        with_browser(&weak, |window, browser| {
            omnibox::closed(&*weak.state()?, window, browser)
        })
    });
}

/// Tells the page Chromium's suggestions changed.
pub fn send_omnibox(state: &State, window: &BrowserWindow, browser: &Browser) {
    if let Some(suggestions) = suggestions(state, browser) {
        let _ = window
            .page
            .web_view
            .send("omnibox.suggestions", &suggestions);
    }
}

/// Tells the page to open the omnibox for `target`; and, if `toggles`, to
/// close it instead if that one is open.
pub fn send_show_omnibox(window: &BrowserWindow, target: Target, toggles: bool) {
    #[derive(Serialize)]
    struct Show {
        target: Target,
        toggles: bool,
    }
    let _ = window
        .page
        .web_view
        .send("omnibox.show", &Show { target, toggles });
}

/// Tells the page to close the omnibox, as a press outside it does.
pub fn send_close_omnibox(window: &BrowserWindow) {
    let _ = window.page.web_view.send("omnibox.hide", &());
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

        assert_eq!(kind(SuggestionKind::Search), "search");
        assert_eq!(kind(SuggestionKind::SearchHistory), "search-history");
        assert_eq!(kind(SuggestionKind::Calculator), "calculator");
        assert_eq!(kind(SuggestionKind::Clipboard), "clipboard");
    }
}
