// Whether the pointer is over something that floats out from a window's edge
// as it is pointed at, or at the edge that brings it out: the sidebar, and
// the window's top bar. The app works it out from each move it sees
// (`PageWindow::watch_pointer`), as the page cannot: it hears no move
// beyond the window or over what the platform lays on its page, as Windows'
// resize edge and maximise button are, and a quick one may cross a thin edge
// between two of its events. The page gives the regions, and is told when
// the answer changes (ipc/sidebar.rs, ipc/window.rs).

use std::cell::{Cell, RefCell};

use serde::Deserialize;
use ts_rs::TS;

use crate::platform::PageWindow;

/// Where the pointer counts for one of them, in points from the page's top
/// left, as the page gives it.
#[derive(Default, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct HoverRegions {
    /// Where it brings it out.
    reveal: Vec<Region>,
    /// Where it keeps it out, once it is.
    keep: Vec<Region>,
    /// Whether it comes out while a button is held, as the sidebar does for a
    /// tab dragged to it.
    reveal_while_pressed: bool,
    /// Whether it is out for something other than the pointer, as a sidebar
    /// docked, or held out by what it opened, is.
    out: bool,
}

/// A rectangle, in points from the page's top left; it may reach beyond the
/// page.
#[derive(Deserialize, TS)]
#[ts(rename = "HoverRegion")]
struct Region {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl Region {
    fn contains(&self, (x, y): (f64, f64)) -> bool {
        (self.x..self.x + self.width).contains(&x) && (self.y..self.y + self.height).contains(&y)
    }
}

/// What one thing that floats out keeps: its regions, and whether the
/// pointer is over it.
#[derive(Default)]
pub struct EdgeHover {
    regions: RefCell<HoverRegions>,
    over: Cell<bool>,
}

impl EdgeHover {
    /// Takes the regions `page` gives, and answers whether the pointer is
    /// over now.
    pub fn follow(&self, page: &PageWindow, regions: HoverRegions) -> bool {
        self.set_regions(regions);
        self.check(page);
        self.is_over()
    }

    fn is_over(&self) -> bool {
        self.over.get()
    }

    fn set_regions(&self, regions: HoverRegions) {
        *self.regions.borrow_mut() = regions;
    }

    /// Checks the pointer over `page` again: whether it is over now, if
    /// that changed.
    pub fn check(&self, page: &PageWindow) -> Option<bool> {
        self.evaluate(
            page.pointer_place(),
            page.owns_pointer(),
            page.pointer_pressed(),
        )
    }

    fn evaluate(
        &self,
        pointer: Option<(f64, f64)>,
        owns_pointer: bool,
        pointer_pressed: bool,
    ) -> Option<bool> {
        // Once over, it stays out while a button is held, until it comes up:
        // a drag of the window by it, whose frame trails the pointer so the
        // pointer seems to leave it, or of a tab out of it.
        if self.over.get() && pointer_pressed {
            return None;
        }
        let regions = self.regions.borrow();
        // Checked again as the button comes up.
        if pointer_pressed && !regions.reveal_while_pressed {
            return None;
        }
        // Once the pointer is over, it is out, though the page has not
        // drawn it yet: what keeps it out counts from then.
        let counted = match self.over.get() || regions.out {
            true => &regions.keep,
            false => &regions.reveal,
        };
        let over = pointer
            .is_some_and(|at| counted.iter().any(|region| region.contains(at)) && owns_pointer);
        (self.over.replace(over) != over).then_some(over)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn regions(out: bool) -> HoverRegions {
        serde_json::from_value(serde_json::json!({
            "reveal": [{ "x": 0.0, "y": 0.0, "width": 8.0, "height": 600.0 }],
            "keep": [{ "x": 0.0, "y": 0.0, "width": 240.0, "height": 600.0 }],
            "revealWhilePressed": true,
            "out": out
        }))
        .unwrap()
    }

    #[test]
    fn region_contains_is_half_open_on_upper_bounds() {
        let region = Region {
            x: 10.0,
            y: 20.0,
            width: 30.0,
            height: 40.0,
        };
        assert!(region.contains((10.0, 20.0)));
        assert!(region.contains((39.9, 59.9)));
        assert!(!region.contains((40.0, 20.0)));
        assert!(!region.contains((10.0, 60.0)));
        assert!(!region.contains((9.9, 20.0)));
    }

    #[test]
    fn hover_uses_reveal_until_open_then_keep_with_press_hold() {
        let hover = EdgeHover::default();
        hover.set_regions(regions(false));

        // Inside keep-only zone does not open while hidden.
        assert_eq!(hover.evaluate(Some((100.0, 100.0)), true, false), None);
        assert!(!hover.is_over());

        // Entering reveal edge opens it.
        assert_eq!(hover.evaluate(Some((4.0, 100.0)), true, false), Some(true));
        assert!(hover.is_over());

        // Moving into keep zone stays open with no redundant transition.
        assert_eq!(hover.evaluate(Some((180.0, 100.0)), true, false), None);
        assert!(hover.is_over());

        // Leaving while mouse button is held keeps it open.
        assert_eq!(hover.evaluate(Some((400.0, 100.0)), false, true), None);
        assert!(hover.is_over());

        // Releasing outside keep closes it.
        assert_eq!(
            hover.evaluate(Some((400.0, 100.0)), true, false),
            Some(false)
        );
        assert!(!hover.is_over());
    }

    #[test]
    fn a_held_button_reveals_only_what_says_so() {
        let hover = EdgeHover::default();
        hover.set_regions(regions(false));
        assert_eq!(hover.evaluate(Some((4.0, 100.0)), true, true), Some(true));

        let hover = EdgeHover::default();
        hover.set_regions(HoverRegions {
            reveal_while_pressed: false,
            ..regions(false)
        });
        // A drag to the edge leaves it away, until the button comes up there.
        assert_eq!(hover.evaluate(Some((4.0, 100.0)), true, true), None);
        assert!(!hover.is_over());
        assert_eq!(hover.evaluate(Some((4.0, 100.0)), true, false), Some(true));
        // Out, a held button keeps it, as anything else.
        assert_eq!(hover.evaluate(Some((400.0, 100.0)), true, true), None);
        assert!(hover.is_over());
    }

    #[test]
    fn hover_uses_keep_when_already_out_and_requires_window_ownership() {
        let hover = EdgeHover::default();
        hover.set_regions(regions(true));

        // Window does not own pointer: stays false.
        assert_eq!(hover.evaluate(Some((150.0, 100.0)), false, false), None);
        // Window owns pointer inside keep region while out=true: flips true.
        assert_eq!(
            hover.evaluate(Some((150.0, 100.0)), true, false),
            Some(true)
        );
        // Pointer disappears: flips false.
        assert_eq!(hover.evaluate(None, true, false), Some(false));
    }
}
