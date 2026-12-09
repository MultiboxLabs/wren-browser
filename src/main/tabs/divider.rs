// The divider between a split's two tabs, as the user drags it. The page
// draws the split at its own ratio while the divider moves, and Chromium
// tells of each step of it as a change to the split. Until the drag ends,
// those changes say nothing anything needs: the page need not be sent its
// tabs again each frame, nor a split pin keep each ratio (pins/settle.rs).
// The drag's last step, which Chromium saves, is told as any change is.

use std::cell::Cell;

use wren::{Error, TabSplit};

thread_local! {
    // The split whose divider is being dragged; there is one pointer.
    static DRAGGED: Cell<Option<TabSplit>> = const { Cell::new(None) };
}

/// Sets `split`'s first tab's share to `ratio`, between 0 and 1, as the
/// user drags its divider: `dragging` until the last step.
pub fn set_ratio(split: TabSplit, ratio: f64, dragging: bool) -> Result<(), Error> {
    DRAGGED.set(dragging.then_some(split));
    split.set_ratio(ratio.clamp(0.0, 1.0), dragging)
}

/// Whether `split`'s divider is being dragged.
pub fn is_dragged(split: TabSplit) -> bool {
    DRAGGED.get() == Some(split)
}

/// Lets go of a drag whose page has gone without ending it, as one that
/// crashed or reloaded under the pointer.
pub fn let_go() {
    DRAGGED.set(None);
}
