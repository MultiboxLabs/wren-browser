use serde::Serialize;
use ts_rs::TS;
use wren::{Browser, MainThread, TabGroup, TabGroupInfo, WebView};

use super::contract::{contract, on};
use super::{WindowRef, with_browser};
use crate::app::State;
use crate::features::sidebar::items::carry;
use crate::features::tabs;
use crate::features::tabs::groups::GroupColor;

contract! {
    /// Collapses an open group, or opens a collapsed one.
    call Toggle = "groups.toggle" { id: String } -> ();
    call Rename = "groups.rename" { id: String, title: String } -> ();
}

/// A tab group, as the sidebar heads its tabs.
#[derive(Serialize, TS)]
#[ts(rename = "TabGroup")]
pub struct Group {
    id: String,
    /// "" for an untitled group.
    title: String,
    color: GroupColor,
    collapsed: bool,
    /// What a drag of it to another window names it by; the app renews it as
    /// each drag ends (sidebar/items/carry.rs).
    carry: Option<String>,
}

impl Group {
    pub fn from_info(state: &State, info: TabGroupInfo) -> Group {
        Group {
            id: info.id.to_string(),
            title: info.title,
            color: info.color.into(),
            collapsed: info.collapsed,
            carry: carry::group_token(state, info.id),
        }
    }
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    on(web_view, window, move |window, of: Toggle| {
        with_browser(window, |_, browser| {
            tabs::groups::toggle(group(mt, browser, &of.id)?).map_err(|error| error.to_string())
        })
    });

    on(web_view, window, move |window, rename: Rename| {
        with_browser(window, |_, browser| {
            tabs::groups::rename(group(mt, browser, &rename.id)?, &rename.title)
                .map_err(|error| error.to_string())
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
    fn group_json_shape() {
        let group = Group {
            id: "g1".into(),
            title: "Docs".into(),
            color: GroupColor::Blue,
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
    }
}
