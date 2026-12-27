// What a panel is drawn with: Direct2D, DirectWrite and WIC, into a 32-bit bitmap
// of premultiplied BGRA pixels, so that DWM composites the menu cleanly over its
// live Acrylic, with grayscale-antialiased text. What is drawn is draw.rs's.

use std::ffi::c_void;

use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_CAP_STYLE_ROUND, D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_FEATURE_LEVEL_DEFAULT,
    D2D1_LINE_JOIN_ROUND, D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_DEFAULT,
    D2D1_RENDER_TARGET_USAGE_NONE, D2D1_STROKE_STYLE_PROPERTIES,
    D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE, D2D1CreateFactory, ID2D1Bitmap, ID2D1DCRenderTarget,
    ID2D1Factory, ID2D1StrokeStyle,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
    DWRITE_FONT_WEIGHT_REGULAR, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT,
    DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
    DWRITE_TEXT_METRICS, DWRITE_TRIMMING, DWRITE_TRIMMING_GRANULARITY_CHARACTER,
    DWRITE_WORD_WRAPPING_NO_WRAP, DWriteCreateFactory, IDWriteFactory, IDWriteFontCollection,
    IDWriteTextFormat, IDWriteTextLayout,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CreateCompatibleDC, CreateDIBSection,
    DIB_RGB_COLORS, DeleteDC, DeleteObject, HBITMAP, HDC, HGDIOBJ, SRCCOPY, SelectObject,
};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICImagingFactory,
    WICBitmapDitherTypeNone, WICBitmapPaletteTypeCustom, WICDecodeMetadataCacheOnLoad,
};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::UI::Shell::SHCreateMemStream;
use windows::core::{BOOL, HSTRING, PCWSTR, w};

use super::draw::Painter;
use super::entries::Entry;
use super::layout::{ICON_FONT_SIZE, LABEL_FONT_SIZE, PanelLayout, SHORTCUT_FONT_SIZE};
use super::selection::Selection;
use super::theme::Palette;

/// What a menu's panels are measured and drawn with, for as long as it is open.
pub(super) struct Renderer {
    dwrite: IDWriteFactory,
    wic: Option<IWICImagingFactory>,
    pub target: ID2D1DCRenderTarget,
    pub round_stroke: ID2D1StrokeStyle,
    pub label_format: IDWriteTextFormat,
    pub shortcut_format: IDWriteTextFormat,
    pub icon_format: Option<IDWriteTextFormat>,
}

/// A panel as it is to be drawn.
pub(super) struct PaintState<'a> {
    pub entries: &'a [Entry],
    pub layout: &'a PanelLayout,
    pub selection: Selection,
    pub palette: &'a Palette,
    pub acrylic: bool,
    pub dpi: u32,
    pub scroll_y: f32,
    /// The active row has a focus ring.
    pub keyboard_focus: bool,
    /// How far it has opened, from 0 to 1.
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
        let target = unsafe { d2d.CreateDCRenderTarget(&props) }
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
            dwrite,
            wic,
            target,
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
        let Some(layout) = self.lay_out(text, format, 4096.0, 64.0) else {
            return 0.0;
        };
        let mut metrics = DWRITE_TEXT_METRICS::default();
        if unsafe { layout.GetMetrics(&mut metrics) }.is_ok() {
            metrics.widthIncludingTrailingWhitespace.ceil()
        } else {
            0.0
        }
    }

    /// Paints the panel into `target_hdc`, `width` by `height` physical pixels.
    pub fn paint(&self, target_hdc: HDC, width: i32, height: i32, state: &PaintState<'_>) {
        if width <= 0 || height <= 0 {
            return;
        }
        let Some(bitmap) = MemoryBitmap::new(target_hdc, width, height) else {
            return;
        };
        let bounds = RECT {
            left: 0,
            top: 0,
            right: width,
            bottom: height,
        };
        if unsafe { self.target.BindDC(bitmap.dc, &bounds) }.is_err() {
            return;
        }
        let dpi = state.dpi.max(96) as f32;
        unsafe {
            self.target.SetDpi(dpi, dpi);
            self.target
                .SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            self.target.BeginDraw();
        }
        Painter::new(self, state, height as f32 / (dpi / 96.0)).draw();
        unsafe {
            let _ = self.target.EndDraw(None, None);
            let _ = BitBlt(
                target_hdc,
                0,
                0,
                width,
                height,
                Some(bitmap.dc),
                0,
                0,
                SRCCOPY,
            );
        }
    }

    /// `text`, laid out in a box of `width` by `height` DIPs.
    pub fn lay_out(
        &self,
        text: &str,
        format: &IDWriteTextFormat,
        width: f32,
        height: f32,
    ) -> Option<IDWriteTextLayout> {
        let wide: Vec<u16> = text.encode_utf16().collect();
        unsafe { self.dwrite.CreateTextLayout(&wide, format, width, height) }.ok()
    }

    pub fn decode_png(&self, bytes: &[u8]) -> Option<ID2D1Bitmap> {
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
        unsafe { self.target.CreateBitmapFromWicBitmap(&converter, None) }.ok()
    }
}

/// A bitmap in memory to draw in, `width` by `height`, and its device context.
struct MemoryBitmap {
    dc: HDC,
    bitmap: HBITMAP,
    /// What the context held before, which it is to hold again as it goes.
    before: HGDIOBJ,
}

impl MemoryBitmap {
    fn new(like: HDC, width: i32, height: i32) -> Option<MemoryBitmap> {
        let dc = unsafe { CreateCompatibleDC(Some(like)) };
        if dc.is_invalid() {
            return None;
        }
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height, // Top-down 32-bit BGRA DIB
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits: *mut c_void = std::ptr::null_mut();
        let made = unsafe { CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0) };
        let Ok(bitmap) = made else {
            let _ = unsafe { DeleteDC(dc) };
            return None;
        };
        let before = unsafe { SelectObject(dc, bitmap.into()) };
        Some(MemoryBitmap { dc, bitmap, before })
    }
}

impl Drop for MemoryBitmap {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.before);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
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
    alignment: DWRITE_TEXT_ALIGNMENT,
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
