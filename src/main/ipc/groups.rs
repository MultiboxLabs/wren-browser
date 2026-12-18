use serde::Serialize;
use wren::{Browser, MainThread, TabGroup, TabGroupColor, WebView};

use super::{WindowRef, failed, with_browser};
use crate::app::State;
use crate::sidebar::items::carry;
use crate::tabs;

/// A tab group, as the sidebar heads its tabs.
#[derive(Serialize)]
pub struct Group {
    id: String,
    /// "" for an untitled group.
    title: String,
    /// Chromium's name for its colour: "grey", "blue", ...
    color: &'static str,
    collapsed: bool,
    /// What a drag of it to another window names it by (sidebar/items/carry.rs).
    carry: Option<String>,
}

impl Group {
    pub fn new(state: &State, group: TabGroup) -> Group {
        let (title, color, collapsed) = match group.info() {
            Ok(info) => (info.title, info.color, info.collapsed),
            Err(_) => (String::new(), TabGroupColor::Grey, false),
        };
        Group {
            id: group.to_string(),
            title,
            color: tabs::groups::color_name(color),
            collapsed,
            carry: carry::group_token(state, group),
        }
    }
}

#[derive(serde::Deserialize)]
struct Rename {
    id: String,
    title: String,
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    // Collapses an open group, or opens a collapsed one.
    let weak = window.clone();
    let _ = web_view.handle("groups.toggle", move |id: String| {
        with_browser(&weak, |_, browser| {
            tabs::groups::toggle(group(mt, browser, &id)?).map_err(failed)
        })
    });

    let weak = window.clone();
    let _ = web_view.handle("groups.rename", move |rename: Rename| {
        with_browser(&weak, |_, browser| {
            tabs::groups::rename(group(mt, browser, &rename.id)?, &rename.title).map_err(failed)
        })
    });
}

// The group an ID from the page names, if it is the Browser's.
fn group(mt: MainThread, browser: &Browser, id: &str) -> Result<TabGroup, String> {
    tabs::group(mt, browser, id).ok_or_else(|| "There is no such group.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn group_and_rename_json_shapes() {
        let group = Group {
            id: "g1".into(),
            title: "Docs".into(),
            color: "blue",
            collapsed: true,
            carry: Some("tok".into()),
        };
        assert_eq!(
            serde_json::to_value(&group).unwrap(),
            json!({
                "id": "g1",
                "title": "Docs",
                "color": "blue",
                "collapsed": true,
                "carry": "tok"
            })
        );

        let rename: Rename =
            serde_json::from_value(json!({ "id": "g1", "title": "Specs" })).unwrap();
        assert_eq!((rename.id.as_str(), rename.title.as_str()), ("g1", "Specs"));
    }
}
