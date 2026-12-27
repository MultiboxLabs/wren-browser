// One open menu, the root's or a submenu's: its window, what it lists, and what
// the user has done in it.

use std::time::Instant;

use windows::Win32::Foundation::{HWND, POINT, RECT};

use super::entries::Entry;
use super::layout::{CONTAINER_PAD_Y, PanelLayout, ROW_HEIGHT};
use super::open_animation::OpenAnimation;
use super::placement::{Monitor, place_root, place_submenu};
use super::popup::{self, Popup, Timer};
use super::render::{PaintState, Renderer};
use super::selection::{self, Selection};
use super::theme::Palette;

/// Slight horizontal overlap of a cascading submenu over its parent's border
/// (matches WinUI 3 MenuFlyoutSubItem positioning).
const SUBMENU_OVERLAP_X: f32 = 4.0;

/// Where a panel goes, and how it is laid out there.
pub(super) struct Placed {
    layout: PanelLayout,
    dpi: u32,
    rect: RECT,
}

impl Placed {
    /// The root menu's, at `anchor`.
    pub fn at(anchor: POINT, entries: &[Entry], renderer: &Renderer) -> Placed {
        Placed::on(anchor, entries, renderer, |monitor, size| {
            place_root(anchor, size, monitor.work)
        })
    }

    /// The submenu's of `parent`'s row at `index`.
    pub fn beside(parent: &Panel, index: usize, entries: &[Entry], renderer: &Renderer) -> Placed {
        let bounds = popup::bounds(parent.popup.hwnd);
        let row_y = parent.layout.rows[index].y - parent.scroll_y;
        let row_top = bounds.top + (row_y * parent.scale()).round() as i32;
        let corner = POINT {
            x: bounds.right,
            y: row_top,
        };
        Placed::on(corner, entries, renderer, |monitor, size| {
            let pixels = |dip: f32| (dip * monitor.scale()).round() as i32;
            // Its first row is level with the one that opens it.
            let top = row_top - pixels(CONTAINER_PAD_Y);
            place_submenu(bounds, top, pixels(SUBMENU_OVERLAP_X), size, monitor.work)
        })
    }

    fn on(
        point: POINT,
        entries: &[Entry],
        renderer: &Renderer,
        place: impl FnOnce(Monitor, (i32, i32)) -> RECT,
    ) -> Placed {
        let monitor = Monitor::for_point(point);
        let layout = PanelLayout::new(
            entries,
            monitor.max_menu_height_dip(),
            |label| renderer.measure_label(label),
            |shortcut| renderer.measure_shortcut(shortcut),
        );
        Placed {
            rect: place(monitor, monitor.size_of(&layout)),
            dpi: monitor.dpi,
            layout,
        }
    }

    /// Whether it is above `anchor`, and so opens up from it.
    pub fn is_above(&self, anchor: POINT) -> bool {
        self.rect.bottom <= anchor.y + 4
    }
}

pub(super) struct Panel {
    pub popup: Popup,
    pub entries: Vec<Entry>,
    pub selection: Selection,
    /// It hears as the pointer leaves it (`popup::hear_leave`).
    pub hears_leave: bool,
    layout: PanelLayout,
    dpi: u32,
    scroll_y: f32,
    opening: OpenAnimation,
    /// When the opening began: not before it shows.
    opened: Option<Instant>,
}

impl Panel {
    /// Makes the panel, out of sight until `show`.
    pub fn new(
        owner: HWND,
        entries: Vec<Entry>,
        placed: Placed,
        upward: bool,
        palette: &Palette,
    ) -> Result<Panel, String> {
        let opening = OpenAnimation::new(placed.rect, upward, popup::animations_enabled());
        Ok(Panel {
            popup: Popup::new(owner, opening.bounds(), palette)?,
            entries,
            selection: Selection::default(),
            hears_leave: false,
            layout: placed.layout,
            dpi: placed.dpi,
            scroll_y: 0.0,
            opening,
            opened: None,
        })
    }

    /// Lists `entries` instead, as `placed`, with the same row active if it can
    /// be. Answers where the window is to go.
    pub fn list(&mut self, entries: Vec<Entry>, placed: Placed) -> RECT {
        self.selection = Selection {
            active: self
                .selection
                .active
                .filter(|&index| selection::enabled(&entries, index).is_some()),
            ..Selection::default()
        };
        self.entries = entries;
        self.layout = placed.layout;
        self.dpi = placed.dpi;
        self.scroll_y = self.scroll_y.clamp(0.0, self.layout.max_scroll());
        self.opening = OpenAnimation::new(placed.rect, self.opening.is_upward(), false);
        self.opened = None;
        placed.rect
    }

    /// Where its window is as it shows, and whether it opens from there.
    pub fn start(&self) -> (RECT, bool) {
        (self.opening.bounds(), !self.opening.is_over())
    }

    /// The opening begins, now that the panel shows.
    pub fn begin_opening(&mut self) {
        self.opened = Some(Instant::now());
        popup::start_timer(self.popup.hwnd, Timer::Opening);
    }

    /// Takes the opening's next step. Answers where the window is to go, if
    /// elsewhere.
    pub fn step_opening(&mut self) -> Option<RECT> {
        let moved = self
            .opened
            .is_some_and(|opened| self.opening.advance(opened.elapsed()));
        if self.opening.is_over() || self.opened.is_none() {
            self.opened = None;
            popup::stop_timer(self.popup.hwnd, Timer::Opening);
        }
        moved.then(|| self.opening.bounds())
    }

    /// The row `client_y` pixels down the window, if it can be chosen.
    pub fn row_at(&self, client_y: i32) -> Option<usize> {
        self.layout
            .hit_test(client_y as f32 / self.scale(), self.scroll_y)
            .filter(|&index| selection::enabled(&self.entries, index).is_some())
    }

    /// Makes the row at `index` active, in sight.
    pub fn select(&mut self, index: usize) {
        self.selection.active = Some(index);
        self.scroll_y = self.layout.scroll_into_view(index, self.scroll_y);
        popup::invalidate(self.popup.hwnd);
    }

    /// Scrolls by the wheel's `notches`, up if positive.
    pub fn scroll(&mut self, notches: f32) {
        let next = self.scroll_y - notches * ROW_HEIGHT * 2.0;
        let next = next.clamp(0.0, self.layout.max_scroll());
        if (next - self.scroll_y).abs() >= 0.5 {
            self.scroll_y = next;
            popup::invalidate(self.popup.hwnd);
        }
    }

    pub fn paint_state<'a>(&'a self, palette: &'a Palette, keyboard_focus: bool) -> PaintState<'a> {
        PaintState {
            entries: &self.entries,
            layout: &self.layout,
            selection: self.selection,
            palette,
            acrylic: self.popup.acrylic,
            dpi: self.dpi,
            scroll_y: self.scroll_y,
            keyboard_focus,
            open_progress: self.opening.progress(),
            opened_upward: self.opening.is_upward(),
        }
    }

    fn scale(&self) -> f32 {
        self.dpi as f32 / 96.0
    }
}
