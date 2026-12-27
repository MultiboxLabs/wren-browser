// What a panel looks like, drawn with Direct2D as WinUI 3's MenuFlyout: its
// surface, each row with its pill, mark, icon, label and key, the strips that say
// there is more to scroll to, and its border. Where each goes is layout.rs's.

use windows::Win32::Graphics::Direct2D::Common::{D2D_RECT_F, D2D1_COLOR_F};
use windows::Win32::Graphics::Direct2D::{
    D2D1_ANTIALIAS_MODE_ALIASED, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
    D2D1_DRAW_TEXT_OPTIONS_CLIP, D2D1_ELLIPSE, D2D1_ROUNDED_RECT, ID2D1DCRenderTarget,
    ID2D1SolidColorBrush,
};
use windows::Win32::Graphics::DirectWrite::IDWriteTextFormat;
use windows_numerics::Vector2;

use super::entries::{Entry, Icon, Mark, Row, RowKind};
use super::layout::{
    CHECK_COL_WIDTH, CHEVRON_WIDTH, ICON_SIZE, MENU_RADIUS, PILL_MARGIN_X, PILL_MARGIN_Y,
    PILL_RADIUS, SCROLL_STRIP_HEIGHT,
};
use super::render::{PaintState, Renderer};

/// How far the rows slide into place as the panel opens.
const OPENING_SLIDE: f32 = 8.0;
/// How opaque a picture is in a row that can't be chosen.
const DISABLED_PICTURE: f32 = 0.4;

/// Draws one panel, in DIPs, between its target's `BeginDraw` and `EndDraw`.
pub(super) struct Painter<'a> {
    renderer: &'a Renderer,
    target: &'a ID2D1DCRenderTarget,
    state: &'a PaintState<'a>,
    width: f32,
    height: f32,
}

/// A box something is drawn in.
#[derive(Clone, Copy)]
struct Slot {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

impl Slot {
    fn rect(self) -> D2D_RECT_F {
        D2D_RECT_F {
            left: self.x,
            top: self.y,
            right: self.x + self.width,
            bottom: self.y + self.height,
        }
    }

    /// The part of a row `width` wide from `x`.
    fn column(self, x: f32, width: f32) -> Slot {
        Slot { x, width, ..self }
    }

    /// The point `x` and `y` from the middle.
    fn off_middle(self, x: f32, y: f32) -> Vector2 {
        point(
            self.x + self.width * 0.5 + x,
            self.y + self.height * 0.5 + y,
        )
    }
}

impl<'a> Painter<'a> {
    /// `height`: as much of the panel as shows now.
    pub fn new(renderer: &'a Renderer, state: &'a PaintState<'a>, height: f32) -> Painter<'a> {
        Painter {
            renderer,
            target: &renderer.target,
            state,
            width: state.layout.width_dip,
            height: height.min(state.layout.view_height_dip).max(1.0),
        }
    }

    pub fn draw(&self) {
        self.surface();
        self.rows();
        self.scroll_strips();
        self.border();
    }

    // Fully transparent over DWM's live Acrylic blur, which has the tint, or
    // solid where transparency effects are off.
    fn surface(&self) {
        let color = if self.state.acrylic {
            D2D1_COLOR_F::default()
        } else {
            self.state.palette.fallback_surface
        };
        unsafe { self.target.Clear(Some(&color)) };
    }

    // Whether there is more above, and below.
    fn has_more(&self) -> (bool, bool) {
        let (layout, scroll_y) = (self.state.layout, self.state.scroll_y);
        (
            layout.scrollable && scroll_y > 0.5,
            layout.scrollable && scroll_y < layout.max_scroll() - 0.5,
        )
    }

    fn rows(&self) {
        let (above, below) = self.has_more();
        let strip = |shows| if shows { SCROLL_STRIP_HEIGHT } else { 0.0 };
        let top = strip(above);
        let bottom = self.height - strip(below);
        let clip = D2D_RECT_F {
            left: 0.0,
            top,
            right: self.width,
            bottom,
        };
        unsafe {
            self.target
                .PushAxisAlignedClip(&clip, D2D1_ANTIALIAS_MODE_ALIASED);
        }

        let slide = if self.state.opened_upward {
            OPENING_SLIDE
        } else {
            -OPENING_SLIDE
        } * (1.0 - self.state.open_progress);
        let spans = self.state.layout.rows.iter();
        for (index, (entry, span)) in self.state.entries.iter().zip(spans).enumerate() {
            let slot = Slot {
                x: 0.0,
                y: span.y - self.state.scroll_y + slide,
                width: self.width,
                height: span.height,
            };
            if slot.y + slot.height < top || slot.y > bottom {
                continue;
            }
            match entry {
                Entry::Separator => self.separator(slot),
                Entry::Row(row) => self.row(index, row, slot),
            }
        }
        unsafe { self.target.PopAxisAlignedClip() };
    }

    fn separator(&self, slot: Slot) {
        let y = (slot.y + slot.height * 0.5).floor() + 0.5;
        if let Some(brush) = self.brush(self.fading(self.state.palette.separator)) {
            let (from, to) = (point(0.0, y), point(self.width, y));
            unsafe { self.target.DrawLine(from, to, &brush, 1.0, None) };
        }
    }

    fn row(&self, index: usize, row: &Row, slot: Slot) {
        let (layout, palette) = (self.state.layout, self.state.palette);
        let (color, secondary) = if row.enabled {
            (palette.text_primary, palette.text_secondary)
        } else {
            (palette.text_disabled, palette.text_disabled)
        };
        let (color, secondary) = (self.fading(color), self.fading(secondary));

        if row.enabled {
            self.pill(index, slot);
        }

        let columns = layout.columns;
        let mark = match row.kind {
            RowKind::Command { mark, .. } => mark,
            RowKind::Submenu(_) => None,
        };
        if let (Some(mark), Some(x)) = (mark, columns.mark_x) {
            let width = if columns.marks_apart {
                CHECK_COL_WIDTH
            } else {
                ICON_SIZE
            };
            self.mark(mark, slot.column(x, width), color);
        }
        if let (Some(icon), Some(x)) = (&row.icon, columns.icon_x)
            && (columns.marks_apart || mark.is_none())
        {
            self.icon(icon, slot.column(x, ICON_SIZE), row.enabled, color);
        }

        let label = slot.column(columns.label_x, layout.row_label_max_widths[index]);
        self.text(&row.label, &self.renderer.label_format, label, color);

        let end = layout.trailing_right_x;
        match &row.kind {
            RowKind::Command { shortcut, .. } => {
                if let Some(shortcut) = shortcut {
                    let room = (end - columns.label_x).max(0.0);
                    let slot = slot.column(columns.label_x, room);
                    let format = &self.renderer.shortcut_format;
                    self.text(shortcut, format, slot, secondary);
                }
            }
            RowKind::Submenu(_) => {
                self.submenu_chevron(slot.column(end - CHEVRON_WIDTH, CHEVRON_WIDTH), secondary);
            }
        }
    }

    // What says a row is active, pressed, or has its submenu open.
    fn pill(&self, index: usize, slot: Slot) {
        let (selection, palette) = (self.state.selection, self.state.palette);
        let is = |row: Option<usize>| row == Some(index);
        let fill = if is(selection.pressed) {
            palette.pressed_fill
        } else if is(selection.active) || is(selection.open) {
            palette.hover_fill
        } else {
            return;
        };
        let pill = |inset: f32| D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: PILL_MARGIN_X + inset,
                top: slot.y + PILL_MARGIN_Y + inset,
                right: self.width - PILL_MARGIN_X - inset,
                bottom: slot.y + slot.height - PILL_MARGIN_Y - inset,
            },
            radiusX: PILL_RADIUS,
            radiusY: PILL_RADIUS,
        };
        if let Some(brush) = self.brush(fill) {
            unsafe { self.target.FillRoundedRectangle(&pill(0.0), &brush) };
        }
        if is(selection.active)
            && self.state.keyboard_focus
            && let Some(brush) = self.brush(palette.focus_ring)
        {
            unsafe {
                self.target
                    .DrawRoundedRectangle(&pill(0.75), &brush, 1.5, None);
            }
        }
    }

    fn mark(&self, mark: Mark, slot: Slot, color: D2D1_COLOR_F) {
        match mark {
            Mark::Check => self.line(
                [
                    slot.off_middle(-4.5, 0.2),
                    slot.off_middle(-1.5, 3.2),
                    slot.off_middle(4.8, -3.3),
                ],
                1.35,
                color,
            ),
            Mark::Radio => {
                let dot = D2D1_ELLIPSE {
                    point: slot.off_middle(0.0, 0.0),
                    radiusX: 2.75,
                    radiusY: 2.75,
                };
                if let Some(brush) = self.brush(color) {
                    unsafe { self.target.FillEllipse(&dot, &brush) };
                }
            }
        }
    }

    fn icon(&self, icon: &Icon, slot: Slot, enabled: bool, color: D2D1_COLOR_F) {
        match icon {
            Icon::Png(png) => {
                let Some(bitmap) = self.renderer.decode_png(png) else {
                    return;
                };
                let square = Slot {
                    y: slot.y + (slot.height - ICON_SIZE) * 0.5,
                    height: ICON_SIZE,
                    ..slot
                };
                let opacity = if enabled { 1.0 } else { DISABLED_PICTURE } * self.opacity();
                unsafe {
                    self.target.DrawBitmap(
                        &bitmap,
                        Some(&square.rect()),
                        opacity,
                        D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                        None,
                    );
                }
            }
            Icon::Glyph(glyph) => {
                if let Some(format) = &self.renderer.icon_format {
                    self.text(glyph.encode_utf8(&mut [0; 4]), format, slot, color);
                }
            }
        }
    }

    fn text(&self, text: &str, format: &IDWriteTextFormat, slot: Slot, color: D2D1_COLOR_F) {
        if text.is_empty() || slot.width <= 1.0 {
            return;
        }
        let laid_out = self.renderer.lay_out(text, format, slot.width, slot.height);
        if let (Some(text), Some(brush)) = (laid_out, self.brush(color)) {
            let at = point(slot.x, slot.y);
            unsafe {
                self.target
                    .DrawTextLayout(at, &text, &brush, D2D1_DRAW_TEXT_OPTIONS_CLIP);
            }
        }
    }

    fn submenu_chevron(&self, slot: Slot, color: D2D1_COLOR_F) {
        // A little right of the middle, as the arrow's own weight is at its left.
        let x = slot.width * 0.15;
        self.line(
            [
                slot.off_middle(x - 2.2, -4.0),
                slot.off_middle(x + 2.0, 0.0),
                slot.off_middle(x - 2.2, 4.0),
            ],
            1.1,
            color,
        );
    }

    // An arrow at each edge there is more past.
    fn scroll_strips(&self) {
        let (above, below) = self.has_more();
        let strip = |y: f32, tip: f32| {
            let slot = Slot {
                x: 0.0,
                y,
                width: self.width,
                height: SCROLL_STRIP_HEIGHT,
            };
            self.line(
                [
                    slot.off_middle(-4.0, -tip),
                    slot.off_middle(0.0, tip),
                    slot.off_middle(4.0, -tip),
                ],
                1.1,
                self.state.palette.text_secondary,
            );
        };
        if above {
            strip(0.0, -2.0);
        }
        if below {
            strip(self.height - SCROLL_STRIP_HEIGHT, 2.0);
        }
    }

    // Crisp 1px WinUI 3 flyout elevation border.
    fn border(&self) {
        let (color, radius) = if self.state.acrylic {
            (self.state.palette.surface_stroke, MENU_RADIUS - 0.5)
        } else {
            (self.state.palette.fallback_border, 0.0)
        };
        let border = D2D1_ROUNDED_RECT {
            rect: D2D_RECT_F {
                left: 0.5,
                top: 0.5,
                right: self.width - 0.5,
                bottom: self.height - 0.5,
            },
            radiusX: radius,
            radiusY: radius,
        };
        if let Some(brush) = self.brush(color) {
            unsafe {
                self.target.DrawRoundedRectangle(&border, &brush, 1.0, None);
            }
        }
    }

    // Two strokes, with round ends, from the first point to the last.
    fn line(&self, [from, by, to]: [Vector2; 3], stroke: f32, color: D2D1_COLOR_F) {
        let Some(brush) = self.brush(color) else {
            return;
        };
        let style = &self.renderer.round_stroke;
        unsafe {
            self.target.DrawLine(from, by, &brush, stroke, Some(style));
            self.target.DrawLine(by, to, &brush, stroke, Some(style));
        }
    }

    fn brush(&self, color: D2D1_COLOR_F) -> Option<ID2D1SolidColorBrush> {
        unsafe { self.target.CreateSolidColorBrush(&color, None) }.ok()
    }

    // How opaque what is in the panel is, as it fades in while it opens.
    fn opacity(&self) -> f32 {
        self.state.open_progress.clamp(0.0, 1.0)
    }

    fn fading(&self, color: D2D1_COLOR_F) -> D2D1_COLOR_F {
        D2D1_COLOR_F {
            a: color.a * self.opacity(),
            ..color
        }
    }
}

fn point(x: f32, y: f32) -> Vector2 {
    Vector2 { X: x, Y: y }
}
