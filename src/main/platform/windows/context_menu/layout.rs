// Where everything in a menu goes, with WinUI 3 MenuFlyout's metrics: how wide
// and tall it is, its rows, and the columns of marks, icons, labels and keys.

use super::entries::{Entry, Row, RowKind};

// --- WinUI 3 MenuFlyout metrics (logical DIPs) ------------------------------

/// Vertical padding above the first row and below the last row.
pub(super) const CONTAINER_PAD_Y: f32 = 3.0;
/// Horizontal inset of each item's hover/active pill from the menu outer edges.
pub(super) const PILL_MARGIN_X: f32 = 4.0;
/// Vertical inset of each item's hover pill within its row slot.
pub(super) const PILL_MARGIN_Y: f32 = 2.0;
/// Corner radius of each item's hover/active pill (WinUI 3 ControlCornerRadius).
pub(super) const PILL_RADIUS: f32 = 4.0;
/// Corner radius of the flyout container (WinUI 3 OverlayCornerRadius / DWMWCP_ROUND).
pub(super) const MENU_RADIUS: f32 = 8.0;
/// Horizontal padding inside an item's hover pill before content / after content.
const PILL_PAD_X: f32 = 11.0;

/// From the menu's outer edges to what is in its rows.
const CONTENT_X: f32 = PILL_MARGIN_X + PILL_PAD_X;

/// Total vertical stride of a command or submenu row (`30px` pill + `2px` top/bottom).
pub(super) const ROW_HEIGHT: f32 = 34.0;
/// Total vertical stride of a full-bleed horizontal separator (`1px` line centered).
const SEPARATOR_HEIGHT: f32 = 9.0;

/// Leading check/radio slot when a panel contains both check/radio items AND icons.
pub(super) const CHECK_COL_WIDTH: f32 = 14.0;
const CHECK_COL_GAP: f32 = 8.0;

/// Leading icon slot (16×16 DIP Fluent glyph or PNG icon) + gap to label.
pub(super) const ICON_SIZE: f32 = 16.0;
const ICON_GAP: f32 = 12.0;

/// Minimum horizontal gap between an item's label and its right-aligned shortcut/chevron.
const TRAILING_GAP: f32 = 24.0;
/// Width reserved for a submenu chevron (`>`).
pub(super) const CHEVRON_WIDTH: f32 = 12.0;

/// Minimum and maximum flyout widths in logical DIPs.
const MIN_MENU_WIDTH: f32 = 140.0;
const MAX_MENU_WIDTH: f32 = 360.0;
/// What a label keeps of its room beside a long shortcut.
const MIN_LABEL_WIDTH: f32 = 24.0;

/// Height of the top/bottom scroll indicator strip when a menu overflows vertically.
pub(super) const SCROLL_STRIP_HEIGHT: f32 = 16.0;

/// Font sizes in logical DIPs.
pub(super) const LABEL_FONT_SIZE: f32 = 14.0;
pub(super) const SHORTCUT_FONT_SIZE: f32 = 12.0;
pub(super) const ICON_FONT_SIZE: f32 = 15.0;

#[derive(Clone, Copy, Debug)]
pub(super) struct RowSpan {
    pub y: f32,
    pub height: f32,
}

#[derive(Clone, Debug)]
pub(super) struct PanelLayout {
    pub width_dip: f32,
    pub content_height_dip: f32,
    pub view_height_dip: f32,
    pub scrollable: bool,
    pub columns: Columns,
    /// Rightmost X coordinate (DIPs) inside the hover pill (for right-aligned shortcuts/chevrons).
    pub trailing_right_x: f32,
    /// Available width (DIPs) for each row's label before trailing shortcut/chevron.
    pub row_label_max_widths: Vec<f32>,
    pub rows: Vec<RowSpan>,
}

impl PanelLayout {
    pub fn max_scroll(&self) -> f32 {
        (self.content_height_dip - self.view_height_dip).max(0.0)
    }

    /// The row or separator `y_dip` down the panel, scrolled by `scroll_y`.
    pub fn hit_test(&self, y_dip: f32, scroll_y: f32) -> Option<usize> {
        let content_y = y_dip + scroll_y;
        self.rows
            .iter()
            .position(|row| content_y >= row.y && content_y < row.y + row.height)
    }

    /// Returns a scroll offset that brings `index` cleanly into view.
    pub fn scroll_into_view(&self, index: usize, current_scroll: f32) -> f32 {
        if !self.scrollable {
            return 0.0;
        }
        let Some(row) = self.rows.get(index) else {
            return current_scroll;
        };
        // Clear of the strips that say there is more.
        let highest = row.y - SCROLL_STRIP_HEIGHT;
        let lowest = row.y + row.height - self.view_height_dip + SCROLL_STRIP_HEIGHT;
        let next = if current_scroll > highest {
            highest
        } else {
            current_scroll.max(lowest)
        };
        next.clamp(0.0, self.max_scroll())
    }

    /// Lays out `entries` in at most `max_height_dip`, given how wide a label
    /// and a shortcut are, in DIPs.
    pub fn new(
        entries: &[Entry],
        max_height_dip: f32,
        measure_label: impl Fn(&str) -> f32,
        measure_shortcut: impl Fn(&str) -> f32,
    ) -> PanelLayout {
        let columns = Columns::for_rows(entries.iter().filter_map(Entry::row));

        // What each row has after its label, and the gap before it.
        let trailing: Vec<f32> = entries
            .iter()
            .map(|entry| match entry.row().map(|row| &row.kind) {
                Some(RowKind::Submenu(_)) => TRAILING_GAP + CHEVRON_WIDTH,
                Some(RowKind::Command {
                    shortcut: Some(shortcut),
                    ..
                }) => TRAILING_GAP + measure_shortcut(shortcut),
                _ => 0.0,
            })
            .collect();
        let widest = entries
            .iter()
            .zip(&trailing)
            .filter_map(|(entry, trailing)| {
                Some(columns.label_x + measure_label(&entry.row()?.label) + trailing + CONTENT_X)
            })
            .fold(MIN_MENU_WIDTH, f32::max);
        let width_dip = widest.ceil().min(MAX_MENU_WIDTH);
        let trailing_right_x = width_dip - CONTENT_X;
        let row_label_max_widths = trailing
            .iter()
            .map(|trailing| (trailing_right_x - columns.label_x - trailing).max(MIN_LABEL_WIDTH))
            .collect();

        let mut y = CONTAINER_PAD_Y;
        let rows = entries
            .iter()
            .map(|entry| {
                let height = match entry {
                    Entry::Separator => SEPARATOR_HEIGHT,
                    Entry::Row(_) => ROW_HEIGHT,
                };
                let span = RowSpan { y, height };
                y += height;
                span
            })
            .collect();

        let content_height_dip = (y + CONTAINER_PAD_Y).ceil();
        let max_height = max_height_dip.max(ROW_HEIGHT + CONTAINER_PAD_Y * 2.0);
        let scrollable = content_height_dip > max_height;
        PanelLayout {
            width_dip,
            content_height_dip,
            view_height_dip: if scrollable {
                max_height.floor()
            } else {
                content_height_dip
            },
            scrollable,
            columns,
            trailing_right_x,
            row_label_max_widths,
            rows,
        }
    }
}

/// Where each row's mark, icon and label start, in DIPs, so they line up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Columns {
    /// None if no row has a mark or an icon.
    pub mark_x: Option<f32>,
    pub icon_x: Option<f32>,
    /// Marks have a column of their own before the icons', and don't take the
    /// icon's place.
    pub marks_apart: bool,
    pub label_x: f32,
}

impl Columns {
    // As WinUI 3's MenuFlyout: no column if no row has an icon or a mark, one
    // that both share, or one each if a row has both.
    fn for_rows<'a>(rows: impl Iterator<Item = &'a Row>) -> Columns {
        let (mut either, mut both) = (false, false);
        for row in rows {
            let (icon, mark) = (row.icon.is_some(), row.is_marked());
            either |= icon || mark;
            both |= icon && mark;
        }
        let icon_x = if both {
            CONTENT_X + CHECK_COL_WIDTH + CHECK_COL_GAP
        } else {
            CONTENT_X
        };
        Columns {
            mark_x: either.then_some(CONTENT_X),
            icon_x: either.then_some(icon_x),
            marks_apart: both,
            label_x: if either {
                icon_x + ICON_SIZE + ICON_GAP
            } else {
                CONTENT_X
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::entries::{Choice, Icon, Mark};
    use super::*;

    fn row(label: &str, icon: Option<char>, mark: Option<Mark>) -> Entry {
        Entry::Row(Row {
            label: label.into(),
            enabled: true,
            icon: icon.map(Icon::Glyph),
            kind: RowKind::Command {
                choice: Choice::App(label.into()),
                mark,
                shortcut: None,
            },
        })
    }

    fn lay_out(entries: &[Entry], max_height: f32) -> PanelLayout {
        let width = |text: &str| text.len() as f32 * 8.0;
        PanelLayout::new(entries, max_height, width, width)
    }

    #[test]
    fn has_no_column_before_the_labels_without_icons_or_marks() {
        let entries = [
            row("New", None, None),
            Entry::Separator,
            row("Exit", None, None),
        ];
        let layout = lay_out(&entries, 800.0);
        assert_eq!(layout.columns.icon_x, None);
        assert_eq!(layout.columns.mark_x, None);
        assert_eq!(layout.columns.label_x, CONTENT_X);
        assert!(!layout.scrollable);
    }

    #[test]
    fn icons_and_marks_share_a_column_until_a_row_has_both() {
        let shared = [row("A", Some('a'), None), row("B", None, Some(Mark::Check))];
        let columns = lay_out(&shared, 800.0).columns;
        assert_eq!(columns.icon_x, columns.mark_x);
        assert_eq!(columns.label_x, CONTENT_X + ICON_SIZE + ICON_GAP);
        assert!(!columns.marks_apart);

        let both = [row("A", Some('a'), Some(Mark::Radio))];
        let columns = lay_out(&both, 800.0).columns;
        assert!(columns.marks_apart);
        assert!(columns.icon_x > columns.mark_x);
    }

    #[test]
    fn scrolls_a_row_clear_of_the_strips() {
        let entries: Vec<Entry> = (0..20).map(|_| row("Row", None, None)).collect();
        let layout = lay_out(&entries, 200.0);
        assert!(layout.scrollable);
        assert_eq!(layout.scroll_into_view(0, 90.0), 0.0);
        assert_eq!(layout.scroll_into_view(3, 60.0), 60.0);
        assert_eq!(layout.scroll_into_view(19, 0.0), layout.max_scroll());
    }
}
