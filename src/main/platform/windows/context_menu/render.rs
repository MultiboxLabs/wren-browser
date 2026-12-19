// Direct2D + DirectWrite + WIC renderer for native WinUI 3 Fluent context menus.
// Draws premultiplied BGRA pixels into a 32-bit DIBSection so DWM composites
// them cleanly over Windows 11 Acrylic (`ACCENT_ENABLE_ACRYLICBLURBEHIND`) with
// crisp grayscale-antialiased text, Fluent icons, PNG icons, checkmarks, and pills.

use std::ffi::c_void;

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D_RECT_F, D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_CAP_STYLE_ROUND, D2D1_DRAW_TEXT_OPTIONS_CLIP,
    D2D1_ELLIPSE, D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_FEATURE_LEVEL_DEFAULT,
    D2D1_LINE_JOIN_ROUND, D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_DEFAULT,
    D2D1_RENDER_TARGET_USAGE_NONE, D2D1_ROUNDED_RECT, D2D1_STROKE_STYLE_PROPERTIES,
    D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE, D2D1CreateFactory, ID2D1Bitmap, ID2D1DCRenderTarget,
    ID2D1Factory, ID2D1StrokeStyle,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
    DWRITE_FONT_WEIGHT_REGULAR, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING, DWRITE_TEXT_METRICS,
    DWRITE_TRIMMING, DWRITE_TRIMMING_GRANULARITY_CHARACTER, DWRITE_WORD_WRAPPING_NO_WRAP,
    DWriteCreateFactory, IDWriteFactory, IDWriteFontCollection, IDWriteTextFormat,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CreateCompatibleDC, CreateDIBSection,
    DIB_RGB_COLORS, DeleteDC, DeleteObject, HDC, SRCCOPY, SelectObject,
};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICImagingFactory,
    WICBitmapDitherTypeNone, WICBitmapPaletteTypeCustom, WICDecodeMetadataCacheOnLoad,
};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::UI::Shell::SHCreateMemStream;
use windows::core::{BOOL, HSTRING, PCWSTR, w};
use windows_numerics::Vector2;

use super::layout::{
    CHECK_COL_WIDTH, CHEVRON_WIDTH, ICON_FONT_SIZE, ICON_SIZE, LABEL_FONT_SIZE, MENU_RADIUS,
    PILL_MARGIN_X, PILL_MARGIN_Y, PILL_RADIUS, PanelLayout, SCROLL_STRIP_HEIGHT,
    SHORTCUT_FONT_SIZE,
};
use super::theme::Palette;
use crate::platform::ContextMenuEntry;

/// Shared Direct2D / DirectWrite / WIC factories held for the lifetime of an
/// active menu session (reused across the root menu and any cascading submenus).
pub(super) struct Renderer {
    d2d: ID2D1Factory,
    dwrite: IDWriteFactory,
    wic: Option<IWICImagingFactory>,
    dc_target: ID2D1DCRenderTarget,
    round_stroke: ID2D1StrokeStyle,
    label_format: IDWriteTextFormat,
    shortcut_format: IDWriteTextFormat,
    icon_format: Option<IDWriteTextFormat>,
}

pub(super) struct PaintState<'a> {
    pub entries: &'a [ContextMenuEntry],
    pub layout: &'a PanelLayout,
    pub palette: Palette,
    pub acrylic: bool,
    pub dpi: u32,
    pub scroll_y: f32,
    pub active_index: Option<usize>,
    pub pressed_index: Option<usize>,
    pub open_submenu_index: Option<usize>,
    pub keyboard_focus: bool,
    pub open_progress: f32,
    pub opened_upward: bool,
}

impl Renderer {
    pub fn new() -> Result<Self, String> {
        let d2d: ID2D1Factory =
            unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None) }
                .map_err(|e| format!("D2D1CreateFactory failed: {e}"))?;
        let dwrite: IDWriteFactory = unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED) }
            .map_err(|e| format!("DWriteCreateFactory failed: {e}"))?;
        let wic: Option<IWICImagingFactory> =
            unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }.ok();

        let props = D2D1_RENDER_TARGET_PROPERTIES {
            r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
            usage: D2D1_RENDER_TARGET_USAGE_NONE,
            minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
        };
        let dc_target = unsafe { d2d.CreateDCRenderTarget(&props) }
            .map_err(|e| format!("CreateDCRenderTarget failed: {e}"))?;

        let stroke_props = D2D1_STROKE_STYLE_PROPERTIES {
            startCap: D2D1_CAP_STYLE_ROUND,
            endCap: D2D1_CAP_STYLE_ROUND,
            lineJoin: D2D1_LINE_JOIN_ROUND,
            ..Default::default()
        };
        let round_stroke = unsafe { d2d.CreateStrokeStyle(&stroke_props, None) }
            .map_err(|e| format!("CreateStrokeStyle failed: {e}"))?;

        let text_family =
            pick_font_family(&dwrite, &[w!("Segoe UI Variable Text"), w!("Segoe UI")]);
        let label_format = create_text_format(
            &dwrite,
            &text_family,
            LABEL_FONT_SIZE,
            DWRITE_TEXT_ALIGNMENT_LEADING,
            true,
        )?;
        let shortcut_format = create_text_format(
            &dwrite,
            &text_family,
            SHORTCUT_FONT_SIZE,
            DWRITE_TEXT_ALIGNMENT_TRAILING,
            false,
        )?;

        let icon_format = pick_existing_font(
            &dwrite,
            &[w!("Segoe Fluent Icons"), w!("Segoe MDL2 Assets")],
        )
        .and_then(|family| {
            create_text_format(
                &dwrite,
                &family,
                ICON_FONT_SIZE,
                DWRITE_TEXT_ALIGNMENT_CENTER,
                false,
            )
            .ok()
        });

        Ok(Self {
            d2d,
            dwrite,
            wic,
            dc_target,
            round_stroke,
            label_format,
            shortcut_format,
            icon_format,
        })
    }

    pub fn measure_label(&self, text: &str) -> f32 {
        self.measure_text(text, &self.label_format)
    }

    pub fn measure_shortcut(&self, text: &str) -> f32 {
        self.measure_text(text, &self.shortcut_format)
    }

    fn measure_text(&self, text: &str, format: &IDWriteTextFormat) -> f32 {
        if text.is_empty() {
            return 0.0;
        }
        let wide: Vec<u16> = text.encode_utf16().collect();
        let Ok(layout) = (unsafe { self.dwrite.CreateTextLayout(&wide, format, 4096.0, 64.0) })
        else {
            return 0.0;
        };
        let mut metrics = DWRITE_TEXT_METRICS::default();
        if unsafe { layout.GetMetrics(&mut metrics) }.is_ok() {
            metrics.widthIncludingTrailingWhitespace.ceil()
        } else {
            0.0
        }
    }

    /// Paints a menu panel into `target_hdc` at physical pixel size `(width_px, height_px)`.
    pub fn paint(&self, target_hdc: HDC, width_px: i32, height_px: i32, state: &PaintState<'_>) {
        if width_px <= 0 || height_px <= 0 {
            return;
        }

        let mem_dc = unsafe { CreateCompatibleDC(Some(target_hdc)) };
        if mem_dc.is_invalid() {
            return;
        }

        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width_px,
                biHeight: -height_px, // Top-down 32-bit BGRA DIB
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        let Ok(dib) =
            (unsafe { CreateDIBSection(Some(mem_dc), &bmi, DIB_RGB_COLORS, &mut bits, None, 0) })
        else {
            unsafe {
                let _ = DeleteDC(mem_dc);
            }
            return;
        };
        let old_bmp = unsafe { SelectObject(mem_dc, dib.into()) };

        let bind_rect = RECT {
            left: 0,
            top: 0,
            right: width_px,
            bottom: height_px,
        };
        if unsafe { self.dc_target.BindDC(mem_dc, &bind_rect) }.is_ok() {
            let dpi = state.dpi.max(96) as f32;
            unsafe {
                self.dc_target.SetDpi(dpi, dpi);
                self.dc_target
                    .SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
                self.dc_target.BeginDraw();
            }

            self.draw_panel(state, height_px as f32 / (dpi / 96.0));

            let _ = unsafe { self.dc_target.EndDraw(None, None) };
            let _ = unsafe {
                BitBlt(
                    target_hdc,
                    0,
                    0,
                    width_px,
                    height_px,
                    Some(mem_dc),
                    0,
                    0,
                    SRCCOPY,
                )
            };
        }

        unsafe {
            SelectObject(mem_dc, old_bmp);
            let _ = DeleteObject(dib.into());
            let _ = DeleteDC(mem_dc);
        }
    }

    fn draw_panel(&self, state: &PaintState<'_>, visible_height_dip: f32) {
        let layout = state.layout;
        let palette = state.palette;
        let width = layout.width_dip;
        let height = visible_height_dip.min(layout.view_height_dip).max(1.0);

        // Clear background: fully transparent over DWM's live Acrylic blur
        // (`ACCENT_ENABLE_ACRYLICBLURBEHIND` supplies the exact light/dark tint),
        // or solid WinUI 3 fallback when transparency effects are disabled.
        let clear_color = if state.acrylic {
            D2D1_COLOR_F {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.0,
            }
        } else {
            palette.fallback_surface
        };
        unsafe { self.dc_target.Clear(Some(&clear_color)) };

        // Clip scrolled content cleanly inside the panel bounds.
        let clip_top = if state.layout.scrollable && state.scroll_y > 0.5 {
            SCROLL_STRIP_HEIGHT
        } else {
            0.0
        };
        let clip_bottom = if state.layout.scrollable && state.scroll_y < layout.max_scroll() - 0.5 {
            height - SCROLL_STRIP_HEIGHT
        } else {
            height
        };
        let content_clip = D2D_RECT_F {
            left: 0.0,
            top: clip_top,
            right: width,
            bottom: clip_bottom,
        };
        unsafe {
            self.dc_target.PushAxisAlignedClip(
                &content_clip,
                windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_ALIASED,
            );
        }

        let content_alpha = state.open_progress.clamp(0.0, 1.0);
        let slide_y = (1.0 - state.open_progress) * if state.opened_upward { 8.0 } else { -8.0 };

        for (index, (entry, row)) in state.entries.iter().zip(&layout.rows).enumerate() {
            let y = row.y - state.scroll_y + slide_y;
            if y + row.height < clip_top || y > clip_bottom {
                continue;
            }
            match entry {
                ContextMenuEntry::Separator => {
                    let line_y = (y + row.height * 0.5).floor() + 0.5;
                    let sep_color = with_alpha(palette.separator, content_alpha);
                    if let Ok(brush) =
                        unsafe { self.dc_target.CreateSolidColorBrush(&sep_color, None) }
                    {
                        unsafe {
                            self.dc_target.DrawLine(
                                pt(0.0, line_y),
                                pt(width, line_y),
                                &brush,
                                1.0,
                                None,
                            );
                        }
                    }
                }
                ContextMenuEntry::Item {
                    label,
                    enabled,
                    checked,
                    radio,
                    shortcut,
                    icon_png,
                    glyph,
                    ..
                } => {
                    let is_active = state.active_index == Some(index);
                    let is_pressed = state.pressed_index == Some(index);
                    if *enabled && (is_active || is_pressed) {
                        self.draw_pill(
                            width,
                            y,
                            row.height,
                            is_pressed,
                            is_active && state.keyboard_focus,
                            palette,
                        );
                    }

                    let text_color = with_alpha(
                        if *enabled {
                            palette.text_primary
                        } else {
                            palette.text_disabled
                        },
                        content_alpha,
                    );
                    let secondary_color = with_alpha(
                        if *enabled {
                            palette.text_secondary
                        } else {
                            palette.text_disabled
                        },
                        content_alpha,
                    );

                    if *checked {
                        if let Some(cx) = layout.check_x {
                            let slot_w = if layout.separate_check_col {
                                CHECK_COL_WIDTH
                            } else {
                                ICON_SIZE
                            };
                            if *radio {
                                self.draw_radio_dot(cx, y, slot_w, row.height, text_color);
                            } else {
                                self.draw_checkmark(cx, y, slot_w, row.height, text_color);
                            }
                        }
                    }

                    let draw_icon = layout.separate_check_col || !*checked;
                    if draw_icon && let Some(ix) = layout.icon_x {
                        self.draw_icon(
                            ix,
                            y,
                            row.height,
                            icon_png.as_deref(),
                            *glyph,
                            *enabled,
                            content_alpha,
                            text_color,
                        );
                    }

                    self.draw_text(
                        label,
                        &self.label_format,
                        layout.label_x,
                        y,
                        layout.row_label_max_widths[index],
                        row.height,
                        text_color,
                    );

                    if let Some(shortcut) = shortcut.as_deref().filter(|s| !s.is_empty()) {
                        let sw = (layout.trailing_right_x - layout.label_x).max(0.0);
                        self.draw_text(
                            shortcut,
                            &self.shortcut_format,
                            layout.label_x,
                            y,
                            sw,
                            row.height,
                            secondary_color,
                        );
                    }
                }
                ContextMenuEntry::Submenu {
                    label,
                    enabled,
                    icon_png,
                    glyph,
                    ..
                } => {
                    let is_open = state.open_submenu_index == Some(index);
                    let is_active = state.active_index == Some(index) || is_open;
                    let is_pressed = state.pressed_index == Some(index);
                    if *enabled && (is_active || is_pressed) {
                        self.draw_pill(
                            width,
                            y,
                            row.height,
                            is_pressed,
                            state.active_index == Some(index) && state.keyboard_focus,
                            palette,
                        );
                    }

                    let text_color = with_alpha(
                        if *enabled {
                            palette.text_primary
                        } else {
                            palette.text_disabled
                        },
                        content_alpha,
                    );
                    let chevron_color = with_alpha(
                        if *enabled {
                            palette.text_secondary
                        } else {
                            palette.text_disabled
                        },
                        content_alpha,
                    );

                    if let Some(ix) = layout.icon_x {
                        self.draw_icon(
                            ix,
                            y,
                            row.height,
                            icon_png.as_deref(),
                            *glyph,
                            *enabled,
                            content_alpha,
                            text_color,
                        );
                    }

                    self.draw_text(
                        label,
                        &self.label_format,
                        layout.label_x,
                        y,
                        layout.row_label_max_widths[index],
                        row.height,
                        text_color,
                    );

                    self.draw_chevron_right(
                        layout.trailing_right_x - CHEVRON_WIDTH,
                        y,
                        CHEVRON_WIDTH,
                        row.height,
                        chevron_color,
                    );
                }
            }
        }

        unsafe { self.dc_target.PopAxisAlignedClip() };

        // Draw subtle top/bottom scroll indicators when a long menu overflows vertically.
        if layout.scrollable {
            if state.scroll_y > 0.5 {
                self.draw_scroll_chevron(
                    width,
                    0.0,
                    SCROLL_STRIP_HEIGHT,
                    true,
                    palette.text_secondary,
                );
            }
            if state.scroll_y < layout.max_scroll() - 0.5 {
                self.draw_scroll_chevron(
                    width,
                    height - SCROLL_STRIP_HEIGHT,
                    SCROLL_STRIP_HEIGHT,
                    false,
                    palette.text_secondary,
                );
            }
        }

        // Crisp 1px WinUI 3 flyout elevation border.
        let border_color = if state.acrylic {
            palette.surface_stroke
        } else {
            palette.fallback_border
        };
        if let Ok(brush) = unsafe { self.dc_target.CreateSolidColorBrush(&border_color, None) } {
            let border_rect = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: 0.5,
                    top: 0.5,
                    right: width - 0.5,
                    bottom: height - 0.5,
                },
                radiusX: if state.acrylic {
                    MENU_RADIUS - 0.5
                } else {
                    0.0
                },
                radiusY: if state.acrylic {
                    MENU_RADIUS - 0.5
                } else {
                    0.0
                },
            };
            unsafe {
                self.dc_target
                    .DrawRoundedRectangle(&border_rect, &brush, 1.0, None);
            }
        }
    }

    fn draw_pill(
        &self,
        menu_width: f32,
        row_y: f32,
        row_height: f32,
        pressed: bool,
        keyboard_focus: bool,
        palette: Palette,
    ) {
        let fill = if pressed {
            palette.pressed_fill
        } else {
            palette.hover_fill
        };
        let rect = D2D_RECT_F {
            left: PILL_MARGIN_X,
            top: row_y + PILL_MARGIN_Y,
            right: menu_width - PILL_MARGIN_X,
            bottom: row_y + row_height - PILL_MARGIN_Y,
        };
        let rounded = D2D1_ROUNDED_RECT {
            rect,
            radiusX: PILL_RADIUS,
            radiusY: PILL_RADIUS,
        };
        if let Ok(brush) = unsafe { self.dc_target.CreateSolidColorBrush(&fill, None) } {
            unsafe { self.dc_target.FillRoundedRectangle(&rounded, &brush) };
        }
        if keyboard_focus
            && let Ok(brush) = unsafe {
                self.dc_target
                    .CreateSolidColorBrush(&palette.focus_ring, None)
            }
        {
            let focus_rect = D2D1_ROUNDED_RECT {
                rect: D2D_RECT_F {
                    left: rect.left + 0.75,
                    top: rect.top + 0.75,
                    right: rect.right - 0.75,
                    bottom: rect.bottom - 0.75,
                },
                radiusX: PILL_RADIUS,
                radiusY: PILL_RADIUS,
            };
            unsafe {
                self.dc_target
                    .DrawRoundedRectangle(&focus_rect, &brush, 1.5, None);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_icon(
        &self,
        x: f32,
        row_y: f32,
        row_height: f32,
        icon_png: Option<&[u8]>,
        glyph: Option<char>,
        enabled: bool,
        content_alpha: f32,
        color: D2D1_COLOR_F,
    ) {
        if let Some(png) = icon_png
            && let Some(bitmap) = self.decode_png_bitmap(png)
        {
            let top = row_y + (row_height - ICON_SIZE) * 0.5;
            let dest = D2D_RECT_F {
                left: x,
                top,
                right: x + ICON_SIZE,
                bottom: top + ICON_SIZE,
            };
            let opacity = if enabled { 1.0 } else { 0.4 } * content_alpha;
            unsafe {
                self.dc_target.DrawBitmap(
                    &bitmap,
                    Some(&dest),
                    opacity,
                    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                    None,
                );
            }
            return;
        }

        if let Some(ch) = glyph
            && let Some(icon_format) = &self.icon_format
        {
            let mut buf = [0u8; 4];
            let s = ch.encode_utf8(&mut buf);
            self.draw_text(s, icon_format, x, row_y, ICON_SIZE, row_height, color);
        }
    }

    fn decode_png_bitmap(&self, bytes: &[u8]) -> Option<ID2D1Bitmap> {
        let wic = self.wic.as_ref()?;
        if bytes.is_empty() || bytes.len() > u32::MAX as usize {
            return None;
        }
        let stream = unsafe { SHCreateMemStream(Some(bytes)) }?;
        let decoder = unsafe {
            wic.CreateDecoderFromStream(&stream, std::ptr::null(), WICDecodeMetadataCacheOnLoad)
        }
        .ok()?;
        let frame = unsafe { decoder.GetFrame(0) }.ok()?;
        let converter = unsafe { wic.CreateFormatConverter() }.ok()?;
        unsafe {
            converter.Initialize(
                &frame,
                &GUID_WICPixelFormat32bppPBGRA,
                WICBitmapDitherTypeNone,
                None,
                0.0,
                WICBitmapPaletteTypeCustom,
            )
        }
        .ok()?;
        unsafe { self.dc_target.CreateBitmapFromWicBitmap(&converter, None) }.ok()
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_text(
        &self,
        text: &str,
        format: &IDWriteTextFormat,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        color: D2D1_COLOR_F,
    ) {
        if text.is_empty() || width <= 1.0 {
            return;
        }
        let wide: Vec<u16> = text.encode_utf16().collect();
        let Ok(layout) = (unsafe { self.dwrite.CreateTextLayout(&wide, format, width, height) })
        else {
            return;
        };
        let Ok(brush) = (unsafe { self.dc_target.CreateSolidColorBrush(&color, None) }) else {
            return;
        };
        unsafe {
            self.dc_target
                .DrawTextLayout(pt(x, y), &layout, &brush, D2D1_DRAW_TEXT_OPTIONS_CLIP);
        }
    }

    fn draw_checkmark(
        &self,
        x: f32,
        row_y: f32,
        slot_width: f32,
        row_height: f32,
        color: D2D1_COLOR_F,
    ) {
        let Ok(brush) = (unsafe { self.dc_target.CreateSolidColorBrush(&color, None) }) else {
            return;
        };
        let cx = x + slot_width * 0.5;
        let cy = row_y + row_height * 0.5;
        let p0 = pt(cx - 4.5, cy + 0.2);
        let p1 = pt(cx - 1.5, cy + 3.2);
        let p2 = pt(cx + 4.8, cy - 3.3);
        unsafe {
            self.dc_target
                .DrawLine(p0, p1, &brush, 1.35, Some(&self.round_stroke));
            self.dc_target
                .DrawLine(p1, p2, &brush, 1.35, Some(&self.round_stroke));
        }
    }

    fn draw_radio_dot(
        &self,
        x: f32,
        row_y: f32,
        slot_width: f32,
        row_height: f32,
        color: D2D1_COLOR_F,
    ) {
        let Ok(brush) = (unsafe { self.dc_target.CreateSolidColorBrush(&color, None) }) else {
            return;
        };
        let ellipse = D2D1_ELLIPSE {
            point: pt(x + slot_width * 0.5, row_y + row_height * 0.5),
            radiusX: 2.75,
            radiusY: 2.75,
        };
        unsafe { self.dc_target.FillEllipse(&ellipse, &brush) };
    }

    fn draw_chevron_right(
        &self,
        x: f32,
        row_y: f32,
        slot_width: f32,
        row_height: f32,
        color: D2D1_COLOR_F,
    ) {
        let Ok(brush) = (unsafe { self.dc_target.CreateSolidColorBrush(&color, None) }) else {
            return;
        };
        let cx = x + slot_width * 0.65;
        let cy = row_y + row_height * 0.5;
        let top = pt(cx - 2.2, cy - 4.0);
        let tip = pt(cx + 2.0, cy);
        let bot = pt(cx - 2.2, cy + 4.0);
        unsafe {
            self.dc_target
                .DrawLine(top, tip, &brush, 1.1, Some(&self.round_stroke));
            self.dc_target
                .DrawLine(tip, bot, &brush, 1.1, Some(&self.round_stroke));
        }
    }

    fn draw_scroll_chevron(
        &self,
        menu_width: f32,
        strip_y: f32,
        strip_height: f32,
        up: bool,
        color: D2D1_COLOR_F,
    ) {
        let Ok(brush) = (unsafe { self.dc_target.CreateSolidColorBrush(&color, None) }) else {
            return;
        };
        let cx = menu_width * 0.5;
        let cy = strip_y + strip_height * 0.5;
        let dy = if up { 2.0 } else { -2.0 };
        let left = pt(cx - 4.0, cy + dy);
        let tip = pt(cx, cy - dy);
        let right = pt(cx + 4.0, cy + dy);
        unsafe {
            self.dc_target
                .DrawLine(left, tip, &brush, 1.1, Some(&self.round_stroke));
            self.dc_target
                .DrawLine(tip, right, &brush, 1.1, Some(&self.round_stroke));
        }
    }

    // Keep d2d field alive for dc_target & round_stroke lifetime.
    #[allow(dead_code)]
    fn _factory(&self) -> &ID2D1Factory {
        &self.d2d
    }
}

fn pt(x: f32, y: f32) -> Vector2 {
    Vector2 { X: x, Y: y }
}

fn with_alpha(mut color: D2D1_COLOR_F, scale: f32) -> D2D1_COLOR_F {
    color.a *= scale;
    color
}

fn pick_existing_font(dwrite: &IDWriteFactory, candidates: &[PCWSTR]) -> Option<HSTRING> {
    let mut collection: Option<IDWriteFontCollection> = None;
    unsafe { dwrite.GetSystemFontCollection(&mut collection, false) }.ok()?;
    let collection = collection?;
    for &candidate in candidates {
        let mut index = 0u32;
        let mut exists = BOOL::from(false);
        if unsafe { collection.FindFamilyName(candidate, &mut index, &mut exists) }.is_ok()
            && exists.as_bool()
        {
            return Some(HSTRING::from(
                unsafe { candidate.to_string() }.unwrap_or_default(),
            ));
        }
    }
    None
}

fn pick_font_family(dwrite: &IDWriteFactory, candidates: &[PCWSTR]) -> HSTRING {
    pick_existing_font(dwrite, candidates).unwrap_or_else(|| HSTRING::from("Segoe UI"))
}

fn create_text_format(
    dwrite: &IDWriteFactory,
    family: &HSTRING,
    size: f32,
    alignment: windows::Win32::Graphics::DirectWrite::DWRITE_TEXT_ALIGNMENT,
    ellipsis: bool,
) -> Result<IDWriteTextFormat, String> {
    let format = unsafe {
        dwrite.CreateTextFormat(
            family,
            None,
            DWRITE_FONT_WEIGHT_REGULAR,
            DWRITE_FONT_STYLE_NORMAL,
            DWRITE_FONT_STRETCH_NORMAL,
            size,
            w!(""),
        )
    }
    .map_err(|e| format!("CreateTextFormat failed: {e}"))?;
    unsafe {
        let _ = format.SetTextAlignment(alignment);
        let _ = format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
        let _ = format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
        if ellipsis && let Ok(sign) = dwrite.CreateEllipsisTrimmingSign(&format) {
            let trimming = DWRITE_TRIMMING {
                granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                delimiter: 0,
                delimiterCount: 0,
            };
            let _ = format.SetTrimming(&trimming, &sign);
        }
    }
    Ok(format)
}
