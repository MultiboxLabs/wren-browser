// The canvas of a window laid out as a stack: the main menu's items that act on
// it, which the page carries out, as it has the rows and what shows of them
// (components/canvas/canvas.ts), the widths it gives its tabs' pages, and where a
// tab dragged in the strip goes (tabs/rows.rs).

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use wren::{MainThread, WebView};

use super::browser::tab;
use super::contract::{contract, on, send};
use super::{WindowRef, with_browser};
use crate::features::tabs::rows::{self, RowPlace};
use crate::features::windows::BrowserWindow;

contract! {
    /// The main menu asks for a step.
    event TakeStep = "canvas.step" (Step);
    /// How wide a tab's page is, as a share of the canvas's room, which the
    /// app keeps with its row.
    call SetWidth = "canvas.setWidth" { tab: i32, width: f64 } -> ();
    /// Moves a tab among the rows, its split with it.
    call MoveTab = "canvas.move" { tab: i32, to: TabMove } -> ();
}

/// What a step on the canvas changes.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "CanvasStepOf")]
pub enum CanvasStep {
    /// The row that shows: the one above (-1) or below (1).
    Row,
    /// The active tab: the one before (-1) or after (1) in its row, round its ends.
    Tab,
    /// The active tab's page: narrower (-1) or wider (1).
    Width,
}

/// What the main menu asks of the canvas of a window laid out as a stack, one
/// way (-1) or the other (1): the row above or below, the tab before or after
/// in the active one's row, or its page narrower or wider.
#[derive(Serialize, TS)]
#[ts(rename = "CanvasStep")]
pub struct Step {
    step: CanvasStep,
    by: isize,
}

/// Where a tab is moved to: right before `beside`, or `after` it, in its row;
/// or `alone`, in a row of its own above that or below it.
#[derive(Deserialize, TS)]
pub struct TabMove {
    beside: i32,
    after: bool,
    alone: bool,
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    on(web_view, window, move |window, set: SetWidth| {
        with_browser(window, |_, browser| {
            let state = window.state()?;
            rows::set_width(&state, browser, tab(mt, browser, set.tab)?, set.width);
            Ok(())
        })
    });

    on(web_view, window, move |window, moved: MoveTab| {
        with_browser(window, |_, browser| {
            let state = window.state()?;
            let TabMove { after, alone, .. } = moved.to;
            let beside = tab(mt, browser, moved.to.beside)?;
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
    send::<TakeStep>(&window.page.web_view, &Step { step, by });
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
