use serde::Serialize;
use ts_rs::TS;
use wren::{BrowserTab, MainThread, SplitLayout, TabSplit, TabSplitInfo, WebView};

use super::contract::{contract, on};
use super::{WindowRef, with_browser};
use crate::features::tabs::divider;

contract! {
    /// The first tab's share, as the divider is dragged and once it is let go.
    call SetRatio = "splits.setRatio" { id: String, ratio: f64, dragging: bool } -> ();
}

/// Two tabs shown side by side, or one above the other, as one.
#[derive(Serialize, TS)]
#[ts(rename = "TabSplit")]
pub struct Split {
    id: String,
    /// The left or top tab's ID.
    first: i32,
    second: i32,
    /// The first tab's share, between 0 and 1.
    ratio: f64,
    /// One above the other.
    stacked: bool,
}

impl Split {
    /// None while the split's tabs are not there to name.
    pub fn from_info(info: TabSplitInfo) -> Option<Split> {
        Some(Split {
            id: info.id.to_string(),
            first: info.first?.id(),
            second: info.second?.id(),
            ratio: info.ratio,
            stacked: info.layout == SplitLayout::Stacked,
        })
    }
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    on(web_view, window, move |window, to: SetRatio| {
        with_browser(window, |_, browser| {
            let split = TabSplit::parse(mt, &to.id)
                .filter(|split| {
                    let first = split.state().ok().and_then(|state| state.first);
                    first.and_then(BrowserTab::browser).as_ref() == Some(browser)
                })
                .ok_or("There is no such split.")?;
            let state = window.state()?;
            divider::set_ratio(&state, split, to.ratio, to.dragging)
                .map_err(|error| error.to_string())
        })
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn split_json_shape() {
        let split = Split {
            id: "sp1".into(),
            first: 10,
            second: 20,
            ratio: 0.35,
            stacked: true,
        };
        assert_eq!(
            serde_json::to_value(&split).unwrap(),
            json!({
                "id": "sp1",
                "first": 10,
                "second": 20,
                "ratio": 0.35,
                "stacked": true
            })
        );
    }
}
