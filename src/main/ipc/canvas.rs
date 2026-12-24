// The canvas of a window laid out as a stack: the main menu's items that act on
// it, which the page carries out, as it has the rows and what shows of them
// (components/canvas/canvas.ts), the widths it gives its tabs' pages, and where a
// tab dragged in the strip goes (tabs/rows.rs). src/renderer/ipc/canvas.ts is the
// page's side.

use serde::{Deserialize, Serialize};
use wren::{MainThread, WebView};

use super::browser::tab;
use super::{TabChanges, WindowRef, with_browser};
use crate::tabs::rows::{self, RowPlace};
use crate::windows::BrowserWindow;

/// What a step on the canvas changes.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CanvasStep {
    /// The row that shows: the one above (-1) or below (1).
    Row,
    /// The active tab: the one before (-1) or after (1) in its row, round its ends.
    Tab,
    /// The active tab's page: narrower (-1) or wider (1).
    Width,
}

#[derive(Serialize)]
struct Step {
    step: CanvasStep,
    by: isize,
}

#[derive(Deserialize)]
struct SetWidth {
    tab: i32,
    width: f64,
}

/// A move of a tab by `beside`, another: into its row, or `alone`, into one of its
/// own above that or below it (`after`).
#[derive(Deserialize)]
struct Move {
    tab: i32,
    beside: i32,
    after: bool,
    alone: bool,
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    // The width of a tab's page, as a share of the canvas's.
    let weak = window.clone();
    let _ = web_view.handle("canvas.setWidth", move |set: SetWidth| {
        with_browser(&weak, |window, browser| {
            let state = weak.state()?;
            let tab = tab(mt, browser, set.tab)?;
            rows::set_width(&state, tab, set.width);
            let mut changes = TabChanges::default();
            changes.hear_tab(tab);
            changes.send(&state, window, browser);
            Ok(())
        })
    });

    let weak = window.clone();
    let _ = web_view.handle("canvas.move", move |moved: Move| {
        with_browser(&weak, |_, browser| {
            let state = weak.state()?;
            let Move { after, alone, .. } = moved;
            let beside = tab(mt, browser, moved.beside)?;
            let place = if alone {
                RowPlace::Alone { tab: beside, after }
            } else {
                RowPlace::Beside { tab: beside, after }
            };
            rows::move_to(&state, mt, browser, tab(mt, browser, moved.tab)?, place)
        })
    });
}

/// Tells the page of a window laid out as a stack to take a step, as the main
/// menu asks.
pub fn send_canvas_step(window: &BrowserWindow, step: CanvasStep, by: isize) {
    let _ = window.page.web_view.send("canvas.step", &Step { step, by });
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_step_says_what_and_which_way() {
        let step = Step {
            step: CanvasStep::Width,
            by: -1,
        };
        assert_eq!(
            serde_json::to_value(step).unwrap(),
            json!({ "step": "width", "by": -1 })
        );
    }
}
