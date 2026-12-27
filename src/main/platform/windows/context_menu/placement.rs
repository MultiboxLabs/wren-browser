// Where a menu goes on the screen, in physical pixels: at the pointer, or beside
// the row that opens it, and always within the monitor's work area. Also whether
// the pointer is on its way to an open submenu.

use windows::Win32::Foundation::{POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};

use super::layout::PanelLayout;

/// Margin kept from the monitor work-area edges when clamping tall/wide menus.
const WORK_AREA_MARGIN: i32 = 4;

/// Monitor work area and effective DPI for a screen point.
#[derive(Clone, Copy, Debug)]
pub(super) struct Monitor {
    pub work: RECT,
    pub dpi: u32,
}

impl Monitor {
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

    /// How large a menu laid out so is, in pixels.
    pub fn size_of(self, layout: &PanelLayout) -> (i32, i32) {
        let pixels = |dip: f32| (dip * self.scale()).ceil() as i32;
        (pixels(layout.width_dip), pixels(layout.view_height_dip))
    }

    pub fn max_menu_height_dip(self) -> f32 {
        let avail_px = (self.work.bottom - self.work.top - WORK_AREA_MARGIN * 2).max(120);
        avail_px as f32 / self.scale()
    }
}

/// The rectangle with its top left at `at`.
pub(super) fn rect_at(at: POINT, (width, height): (i32, i32)) -> RECT {
    RECT {
        left: at.x,
        top: at.y,
        right: at.x + width,
        bottom: at.y + height,
    }
}

// The left and top edges a menu of a size can have in `work`: the least and
// the most of each.
fn room(work: RECT, (width, height): (i32, i32)) -> (POINT, POINT) {
    let least = POINT {
        x: work.left + WORK_AREA_MARGIN,
        y: work.top + WORK_AREA_MARGIN,
    };
    let most = POINT {
        x: (work.right - WORK_AREA_MARGIN - width).max(least.x),
        y: (work.bottom - WORK_AREA_MARGIN - height).max(least.y),
    };
    (least, most)
}

/// Places the root context menu at `anchor`, flipping left/up if it would clip the monitor work area.
pub(super) fn place_root(anchor: POINT, size: (i32, i32), work: RECT) -> RECT {
    let (least, most) = room(work, size);
    // From `at` if it fits there, else up to it, else as far as it goes.
    let along = |at: i32, length: i32, end: i32, least: i32, most: i32| {
        if at + length <= end - WORK_AREA_MARGIN {
            at
        } else if at - length >= least {
            at - length
        } else {
            most
        }
        .clamp(least, most)
    };
    let at = POINT {
        x: along(anchor.x, size.0, work.right, least.x, most.x),
        y: along(anchor.y, size.1, work.bottom, least.y, most.y),
    };
    rect_at(at, size)
}

/// Places a cascading submenu beside its parent panel, over its edge by
/// `overlap`, with its first row level with the one that opens it, so its top is
/// at `row_top`, flipping to the
/// left of the parent when the right side would overflow the monitor work area.
pub(super) fn place_submenu(
    parent: RECT,
    row_top: i32,
    overlap: i32,
    size: (i32, i32),
    work: RECT,
) -> RECT {
    let (least, most) = room(work, size);
    let right_x = parent.right - overlap;
    let left_x = parent.left - size.0 + overlap;
    let x = if right_x + size.0 <= work.right - WORK_AREA_MARGIN {
        right_x
    } else if left_x >= least.x {
        left_x
    } else if work.right - parent.right >= parent.left - work.left {
        most.x
    } else {
        least.x
    };
    let at = POINT {
        x: x.clamp(least.x, most.x),
        y: row_top.clamp(least.y, most.y),
    };
    rect_at(at, size)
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
    use super::*;

    #[test]
    fn flips_root_menu_near_bottom_right_monitor_edge() {
        let work = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        };
        let pos = place_root(POINT { x: 1850, y: 980 }, (220, 300), work);
        assert_eq!(pos.left, 1850 - 220);
        assert_eq!(pos.top, 980 - 300);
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
        let pos = place_submenu(parent, 896, 4, (240, 260), work);
        assert_eq!(pos.left, parent.left - 240 + 4);
        assert!(pos.bottom <= work.bottom - WORK_AREA_MARGIN);
    }

    #[test]
    fn clamps_root_menu_on_negative_coordinate_secondary_monitor() {
        let work = RECT {
            left: -1920,
            top: 0,
            right: 0,
            bottom: 1080,
        };
        let pos = place_root(POINT { x: -50, y: 100 }, (220, 200), work);
        assert_eq!(pos.left, -50 - 220);
        assert!(pos.left >= work.left + WORK_AREA_MARGIN);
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
