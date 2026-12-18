use serde::{Deserialize, Serialize};
use wren::{BrowserTab, MainThread, SplitLayout, TabSplit, WebView};

use super::{WindowRef, failed, with_browser};
use crate::tabs::divider;

/// Two tabs shown side by side, or one above the other, as one.
#[derive(Serialize)]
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
    pub fn new(split: TabSplit) -> Option<Split> {
        let state = split.state().ok()?;
        Some(Split {
            id: split.to_string(),
            first: state.first?.id(),
            second: state.second?.id(),
            ratio: state.ratio,
            stacked: state.layout == SplitLayout::Stacked,
        })
    }
}

#[derive(Deserialize)]
struct Ratio {
    id: String,
    ratio: f64,
    /// While the divider is still being dragged.
    dragging: bool,
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    // The divider between a split's tabs, as it is dragged.
    let weak = window.clone();
    let _ = web_view.handle("splits.setRatio", move |to: Ratio| {
        with_browser(&weak, |_, browser| {
            let split = TabSplit::parse(mt, &to.id)
                .filter(|split| {
                    let first = split.state().ok().and_then(|state| state.first);
                    first.and_then(BrowserTab::browser).as_ref() == Some(browser)
                })
                .ok_or("There is no such split.")?;
            let state = weak.state()?;
            divider::set_ratio(&state, split, to.ratio, to.dragging).map_err(failed)
        })
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn split_and_ratio_json_shapes() {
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

        let ratio: Ratio =
            serde_json::from_value(json!({ "id": "sp1", "ratio": 0.6, "dragging": true })).unwrap();
        assert_eq!(ratio.id, "sp1");
        assert_eq!(ratio.ratio, 0.6);
        assert!(ratio.dragging);
    }
}
