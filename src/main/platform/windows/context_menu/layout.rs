// WinUI 3 MenuFlyout layout geometry, DPI-aware measurement, and multi-monitor
// work-area placement (root menu and cascading submenus).

use windows::Win32::Foundation::{POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};

use super::entries::ContextMenuEntry;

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
pub(super) const PILL_PAD_X: f32 = 11.0;

/// Total vertical stride of a command or submenu row (`30px` pill + `2px` top/bottom).
pub(super) const ROW_HEIGHT: f32 = 34.0;
/// Total vertical stride of a full-bleed horizontal separator (`1px` line centered).
pub(super) const SEPARATOR_HEIGHT: f32 = 9.0;

/// Leading check/radio slot when a panel contains both check/radio items AND icons.
pub(super) const CHECK_COL_WIDTH: f32 = 14.0;
pub(super) const CHECK_COL_GAP: f32 = 8.0;

/// Leading icon slot (16×16 DIP Fluent glyph or PNG icon) + gap to label.
pub(super) const ICON_SIZE: f32 = 16.0;
pub(super) const ICON_GAP: f32 = 12.0;

/// Minimum horizontal gap between an item's label and its right-aligned shortcut/chevron.
pub(super) const TRAILING_GAP: f32 = 24.0;
/// Width reserved for a submenu chevron (`>`).
pub(super) const CHEVRON_WIDTH: f32 = 12.0;

/// Minimum and maximum flyout widths in logical DIPs.
pub(super) const MIN_MENU_WIDTH: f32 = 140.0;
pub(super) const MAX_MENU_WIDTH: f32 = 360.0;

/// Slight horizontal overlap of a cascading submenu over its parent's border
/// (matches WinUI 3 MenuFlyoutSubItem positioning).
pub(super) const SUBMENU_OVERLAP_X: f32 = 4.0;
/// Margin kept from the monitor work-area edges when clamping tall/wide menus.
pub(super) const WORK_AREA_MARGIN: i32 = 4;
/// Height of the top/bottom scroll indicator strip when a menu overflows vertically.
pub(super) const SCROLL_STRIP_HEIGHT: f32 = 16.0;

/// Font sizes in logical DIPs.
pub(super) const LABEL_FONT_SIZE: f32 = 14.0;
pub(super) const SHORTCUT_FONT_SIZE: f32 = 12.0;
pub(super) const ICON_FONT_SIZE: f32 = 15.0;

#[derive(Clone, Copy, Debug)]
pub(super) struct RowLayout {
    pub y: f32,
    pub height: f32,
}

#[derive(Clone, Debug)]
pub(super) struct PanelLayout {
    pub width_dip: f32,
    pub content_height_dip: f32,
    pub view_height_dip: f32,
    pub scrollable: bool,
    /// Whether the panel allocates a separate leading check column before the icon column.
    pub separate_check_col: bool,
    /// X offset (DIPs) of the leading icon / single check slot, if allocated.
    pub icon_x: Option<f32>,
    /// X offset (DIPs) of the separate check slot, if `separate_check_col` is true.
    pub check_x: Option<f32>,
    /// X offset (DIPs) where item labels begin.
    pub label_x: f32,
    /// Rightmost X coordinate (DIPs) inside the hover pill (for right-aligned shortcuts/chevrons).
    pub trailing_right_x: f32,
    /// Available width (DIPs) for each row's label before trailing shortcut/chevron.
    pub row_label_max_widths: Vec<f32>,
    pub rows: Vec<RowLayout>,
}

impl PanelLayout {
    pub fn max_scroll(&self) -> f32 {
        (self.content_height_dip - self.view_height_dip).max(0.0)
    }

    /// Hit-tests a DIP `(x, y)` point inside the panel client area against rows,
    /// accounting for vertical scroll offset.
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
        let top_pad = SCROLL_STRIP_HEIGHT;
        let bottom_pad = SCROLL_STRIP_HEIGHT;
        let mut next = current_scroll;
        if row.y < next + top_pad {
            next = (row.y - top_pad).max(0.0);
        } else if row.y + row.height > next + self.view_height_dip - bottom_pad {
            next = (row.y + row.height - self.view_height_dip + bottom_pad).min(self.max_scroll());
        }
        next.clamp(0.0, self.max_scroll())
    }
}

/// Computes WinUI 3 panel geometry given measured label/shortcut widths in DIPs.
pub(super) fn compute_panel_layout(
    entries: &[ContextMenuEntry],
    max_height_dip: f32,
    mut measure_label: impl FnMut(&str) -> f32,
    mut measure_shortcut: impl FnMut(&str) -> f32,
) -> PanelLayout {
    let mut has_icon = false;
    let mut has_check = false;
    let mut any_item_has_both = false;

    for entry in entries {
        match entry {
            ContextMenuEntry::Item {
                checked,
                icon_png,
                glyph,
                ..
            } => {
                let icon = icon_png.is_some() || glyph.is_some();
                has_icon |= icon;
                has_check |= *checked;
                if icon && *checked {
                    any_item_has_both = true;
                }
            }
            ContextMenuEntry::Submenu {
                icon_png, glyph, ..
            } => {
                has_icon |= icon_png.is_some() || glyph.is_some();
            }
            ContextMenuEntry::Separator => {}
        }
    }

    // Leading gutter rules (matching WinUI 3 MenuFlyout):
    // - If NO item has an icon or checkmark, collapse the gutter completely.
    // - If items have icons OR checkmarks (never both on the same item), share
    //   one 16 DIP leading slot so text aligns cleanly across every row.
    // - If an item needs both a checkmark and an icon simultaneously, allocate
    //   a dedicated check column before the icon column.
    let content_left = PILL_MARGIN_X + PILL_PAD_X;
    let separate_check_col = any_item_has_both;
    let (check_x, icon_x, label_x) = if separate_check_col {
        let cx = content_left;
        let ix = cx + CHECK_COL_WIDTH + CHECK_COL_GAP;
        let lx = ix + ICON_SIZE + ICON_GAP;
        (Some(cx), Some(ix), lx)
    } else if has_icon || has_check {
        let ix = content_left;
        let lx = ix + ICON_SIZE + ICON_GAP;
        (Some(ix), Some(ix), lx)
    } else {
        (None, None, content_left)
    };

    let content_right_pad = PILL_MARGIN_X + PILL_PAD_X;
    let mut max_row_width: f32 = MIN_MENU_WIDTH;
    let mut trailing_widths = Vec::with_capacity(entries.len());

    for entry in entries {
        let (label_w, trailing_w) = match entry {
            ContextMenuEntry::Separator => (0.0, 0.0),
            ContextMenuEntry::Item {
                label, shortcut, ..
            } => {
                let lw = measure_label(label);
                let sw = shortcut
                    .as_deref()
                    .filter(|s| !s.is_empty())
                    .map(&mut measure_shortcut)
                    .unwrap_or(0.0);
                // When a panel also has submenus, keep shortcut labels comfortably
                // clear of the right edge while aligning cleanly.
                let tw = if sw > 0.0 { TRAILING_GAP + sw } else { 0.0 };
                (lw, tw)
            }
            ContextMenuEntry::Submenu { label, .. } => {
                let lw = measure_label(label);
                (lw, TRAILING_GAP + CHEVRON_WIDTH)
            }
        };
        trailing_widths.push(trailing_w);
        let row_w = label_x + label_w + trailing_w + content_right_pad;
        if row_w > max_row_width {
            max_row_width = row_w;
        }
    }

    let width_dip = max_row_width.ceil().clamp(MIN_MENU_WIDTH, MAX_MENU_WIDTH);
    let trailing_right_x = width_dip - content_right_pad;

    let mut rows = Vec::with_capacity(entries.len());
    let mut row_label_max_widths = Vec::with_capacity(entries.len());
    let mut y = CONTAINER_PAD_Y;

    for (entry, trailing_w) in entries.iter().zip(trailing_widths) {
        let height = match entry {
            ContextMenuEntry::Separator => SEPARATOR_HEIGHT,
            ContextMenuEntry::Item { .. } | ContextMenuEntry::Submenu { .. } => ROW_HEIGHT,
        };
        rows.push(RowLayout { y, height });
        let avail = (trailing_right_x - label_x - trailing_w).max(24.0);
        row_label_max_widths.push(avail);
        y += height;
    }

    let content_height_dip = (y + CONTAINER_PAD_Y).ceil();
    let max_h = max_height_dip.max(ROW_HEIGHT + CONTAINER_PAD_Y * 2.0);
    let scrollable = content_height_dip > max_h;
    let view_height_dip = if scrollable {
        max_h.floor()
    } else {
        content_height_dip
    };

    PanelLayout {
        width_dip,
        content_height_dip,
        view_height_dip,
        scrollable,
        separate_check_col,
        icon_x,
        check_x,
        label_x,
        trailing_right_x,
        row_label_max_widths,
        rows,
    }
}

/// Monitor work area and effective DPI for a screen point.
#[derive(Clone, Copy, Debug)]
pub(super) struct MonitorMetrics {
    pub work: RECT,
    pub dpi: u32,
}

impl MonitorMetrics {
    pub fn for_point(pt: POINT) -> Self {
        let monitor = unsafe { MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST) };
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let work = if unsafe { GetMonitorInfoW(monitor, &mut info) }.as_bool() {
            info.rcWork
        } else {
            RECT {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1080,
            }
        };
        let mut dpi_x = 96u32;
        let mut dpi_y = 96u32;
        let dpi = if unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y) }
            .is_ok()
        {
            dpi_x.max(96)
        } else {
            96
        };
        Self { work, dpi }
    }

    pub fn scale(self) -> f32 {
        self.dpi as f32 / 96.0
    }

    pub fn max_menu_height_dip(self) -> f32 {
        let avail_px = (self.work.bottom - self.work.top - WORK_AREA_MARGIN * 2).max(120);
        avail_px as f32 / self.scale()
    }
}

/// Places the root context menu at `(anchor_x, anchor_y)` in physical screen
/// pixels, flipping left/up if it would clip the monitor work area.
pub(super) fn place_root(anchor: POINT, width_px: i32, height_px: i32, work: RECT) -> POINT {
    let min_x = work.left + WORK_AREA_MARGIN;
    let max_x = (work.right - WORK_AREA_MARGIN - width_px).max(min_x);
    let min_y = work.top + WORK_AREA_MARGIN;
    let max_y = (work.bottom - WORK_AREA_MARGIN - height_px).max(min_y);

    let x = if anchor.x + width_px <= work.right - WORK_AREA_MARGIN {
        anchor.x
    } else if anchor.x - width_px >= min_x {
        anchor.x - width_px
    } else {
        max_x
    };

    let y = if anchor.y + height_px <= work.bottom - WORK_AREA_MARGIN {
        anchor.y
    } else if anchor.y - height_px >= min_y {
        anchor.y - height_px
    } else {
        max_y
    };

    POINT {
        x: x.clamp(min_x, max_x),
        y: y.clamp(min_y, max_y),
    }
}

/// Places a cascading submenu beside its parent panel (`parent_rect`), aligned
/// to the parent trigger row's screen top (`row_top_screen_y`), flipping to the
/// left of the parent when the right side would overflow the monitor work area.
pub(super) fn place_submenu(
    parent_rect: RECT,
    row_top_screen_y: i32,
    pad_top_px: i32,
    overlap_px: i32,
    width_px: i32,
    height_px: i32,
    work: RECT,
) -> POINT {
    let min_x = work.left + WORK_AREA_MARGIN;
    let max_x = (work.right - WORK_AREA_MARGIN - width_px).max(min_x);
    let min_y = work.top + WORK_AREA_MARGIN;
    let max_y = (work.bottom - WORK_AREA_MARGIN - height_px).max(min_y);

    let right_x = parent_rect.right - overlap_px;
    let left_x = parent_rect.left - width_px + overlap_px;
    let x = if right_x + width_px <= work.right - WORK_AREA_MARGIN {
        right_x
    } else if left_x >= min_x {
        left_x
    } else if (work.right - parent_rect.right) >= (parent_rect.left - work.left) {
        max_x
    } else {
        min_x
    };

    let desired_y = row_top_screen_y - pad_top_px;
    POINT {
        x: x.clamp(min_x, max_x),
        y: desired_y.clamp(min_y, max_y),
    }
}

/// Returns whether moving from `prev` to `curr` heads inside the safe diagonal
/// corridor toward `submenu_rect` (prevents accidental submenu closure while
/// steering diagonally from a parent row into an open child submenu).
pub(super) fn moving_toward_submenu(prev: POINT, curr: POINT, submenu_rect: RECT) -> bool {
    let to_right = submenu_rect.left >= prev.x;
    let to_left = submenu_rect.right <= prev.x;
    if to_right && curr.x <= prev.x {
        return false;
    }
    if to_left && curr.x >= prev.x {
        return false;
    }
    if !to_right && !to_left {
        return false;
    }

    let edge_x = if to_right {
        submenu_rect.left
    } else {
        submenu_rect.right
    };
    let top = POINT {
        x: edge_x,
        y: submenu_rect.top - 12,
    };
    let bottom = POINT {
        x: edge_x,
        y: submenu_rect.bottom + 12,
    };
    point_in_triangle(curr, prev, top, bottom)
}

fn point_in_triangle(p: POINT, a: POINT, b: POINT, c: POINT) -> bool {
    let sign = |p1: POINT, p2: POINT, p3: POINT| -> i64 {
        i64::from(p1.x - p3.x) * i64::from(p2.y - p3.y)
            - i64::from(p2.x - p3.x) * i64::from(p1.y - p3.y)
    };
    let d1 = sign(p, a, b);
    let d2 = sign(p, b, c);
    let d3 = sign(p, c, a);
    let has_neg = d1 < 0 || d2 < 0 || d3 < 0;
    let has_pos = d1 > 0 || d2 > 0 || d3 > 0;
    !(has_neg && has_pos)
}

#[cfg(test)]
mod tests {
    use super::super::entries::Choice;
    use super::*;

    fn item(
        label: &str,
        glyph: Option<char>,
        checked: bool,
        shortcut: Option<&str>,
    ) -> ContextMenuEntry {
        ContextMenuEntry::Item {
            choice: Choice::App(label.into()),
            label: label.into(),
            enabled: true,
            checked,
            radio: false,
            shortcut: shortcut.map(str::to_owned),
            icon_png: None,
            glyph,
        }
    }

    #[test]
    fn collapses_icon_gutter_when_no_icons_or_checks() {
        let entries = vec![
            item("New", None, false, None),
            item("Open", None, false, None),
            ContextMenuEntry::Separator,
            item("Exit", None, false, None),
        ];
        let layout = compute_panel_layout(
            &entries,
            800.0,
            |s| s.len() as f32 * 8.0,
            |s| s.len() as f32 * 7.0,
        );
        assert!(layout.icon_x.is_none());
        assert!(layout.check_x.is_none());
        assert_eq!(layout.label_x, PILL_MARGIN_X + PILL_PAD_X);
        assert!(!layout.scrollable);
    }

    #[test]
    fn aligns_all_labels_when_any_item_has_icon() {
        let entries = vec![
            item("Share", Some('\u{E72D}'), false, None),
            item("Rename", None, false, None),
        ];
        let layout = compute_panel_layout(
            &entries,
            800.0,
            |s| s.len() as f32 * 8.0,
            |s| s.len() as f32 * 7.0,
        );
        assert_eq!(layout.icon_x, Some(PILL_MARGIN_X + PILL_PAD_X));
        assert_eq!(
            layout.label_x,
            PILL_MARGIN_X + PILL_PAD_X + ICON_SIZE + ICON_GAP
        );
        assert!(!layout.separate_check_col);
    }

    #[test]
    fn flips_root_menu_near_bottom_right_monitor_edge() {
        let work = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        };
        let pos = place_root(POINT { x: 1850, y: 980 }, 220, 300, work);
        assert_eq!(pos.x, 1850 - 220);
        assert_eq!(pos.y, 980 - 300);
    }

    #[test]
    fn flips_submenu_to_left_near_right_edge_and_clamps_vertically() {
        let work = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        };
        let parent = RECT {
            left: 1680,
            top: 700,
            right: 1900,
            bottom: 1000,
        };
        let pos = place_submenu(parent, 900, 4, 4, 240, 260, work);
        assert_eq!(pos.x, parent.left - 240 + 4);
        assert!(pos.y + 260 <= work.bottom - WORK_AREA_MARGIN);
    }

    #[test]
    fn clamps_root_menu_on_negative_coordinate_secondary_monitor() {
        let work = RECT {
            left: -1920,
            top: 0,
            right: 0,
            bottom: 1080,
        };
        let pos = place_root(POINT { x: -50, y: 100 }, 220, 200, work);
        assert_eq!(pos.x, -50 - 220);
        assert!(pos.x >= work.left + WORK_AREA_MARGIN);
    }

    #[test]
    fn diagonal_corridor_detects_movement_toward_submenu() {
        let submenu = RECT {
            left: 300,
            top: 100,
            right: 500,
            bottom: 300,
        };
        assert!(moving_toward_submenu(
            POINT { x: 250, y: 150 },
            POINT { x: 270, y: 180 },
            submenu
        ));
        assert!(!moving_toward_submenu(
            POINT { x: 250, y: 150 },
            POINT { x: 250, y: 200 },
            submenu
        ));
    }
}
