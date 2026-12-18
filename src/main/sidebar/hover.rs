// Whether the pointer is over a window's floating sidebar, or at the edge
// that brings it out. The app works it out from each move it sees
// (`PageWindow::watch_pointer`), as the page cannot: it hears no move beyond
// the window, and a quick one may cross a thin edge between two of its
// events. The page gives the regions, and is told when the answer changes
// (ipc/sidebar.rs).

use std::cell::{Cell, RefCell};

use serde::Deserialize;

use crate::platform::PageWindow;

/// Where the pointer counts, in points from the page's top left, as the
/// page gives it.
#[derive(Default, Deserialize)]
pub struct SidebarRegions {
    /// Where it brings the sidebar out.
    reveal: Vec<Region>,
    /// Where it keeps the sidebar out, once it is.
    keep: Vec<Region>,
    /// Whether the sidebar is out for something other than the pointer:
    /// docked, or held out by what it opened.
    out: bool,
}

/// A rectangle; it may reach beyond the page.
#[derive(Deserialize)]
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

#[derive(Default)]
pub struct SidebarHover {
    regions: RefCell<SidebarRegions>,
    over: Cell<bool>,
}

impl SidebarHover {
    pub fn is_over(&self) -> bool {
        self.over.get()
    }

    pub fn set_regions(&self, regions: SidebarRegions) {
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
        // Once the pointer is over, the sidebar is out, though the page has
        // not drawn it yet: what keeps it out counts from then.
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

    fn regions(out: bool) -> SidebarRegions {
        serde_json::from_value(serde_json::json!({
            "reveal": [{ "x": 0.0, "y": 0.0, "width": 8.0, "height": 600.0 }],
            "keep": [{ "x": 0.0, "y": 0.0, "width": 240.0, "height": 600.0 }],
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
        let hover = SidebarHover::default();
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
    fn hover_uses_keep_when_already_out_and_requires_window_ownership() {
        let hover = SidebarHover::default();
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
