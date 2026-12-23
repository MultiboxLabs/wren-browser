// Windows' side of platform/files.rs: Shell's IShellItemImageFactory draws a
// file's thumbnail on a worker thread, SHGetImageList fetches high-resolution
// file-type icons, SHGetFileInfoW names file kinds, WIC encodes PNGs, and
// SHDoDragDrop drags a file to another app.

use std::ffi::c_void;
use std::path::Path;
use std::sync::Mutex;

use windows::Win32::Foundation::{
    ERROR_LOCK_VIOLATION, ERROR_SHARING_VIOLATION, GENERIC_READ, HWND, RPC_E_CHANGED_MODE, S_FALSE,
    S_OK, SIZE,
};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, GetDIBits, GetObjectW, HBITMAP,
};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_ContainerFormatPng, GUID_WICPixelFormat32bppBGRA,
    GUID_WICPixelFormat32bppPBGRA, IWICBitmapSource, IWICImagingFactory, WICBitmapDitherTypeNone,
    WICBitmapEncoderNoCache, WICBitmapInterpolationModeHighQualityCubic,
    WICBitmapPaletteTypeCustom, WICDecodeMetadataCacheOnLoad,
};
use windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoUninitialize, IDataObject, STATFLAG_NONAME, STATSTG, STREAM_SEEK_SET,
};
use windows::Win32::System::Ole::{DROPEFFECT_COPY, DROPEFFECT_LINK, IDropSource};
use windows::Win32::UI::Controls::{IImageList, ILD_TRANSPARENT};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyState, VK_LBUTTON};
use windows::Win32::UI::Shell::{
    BHID_DataObject, IShellItem, IShellItemImageFactory, SHCreateItemFromParsingName,
    SHCreateMemStream, SHDoDragDrop, SHFILEINFOW, SHGFI_SYSICONINDEX, SHGFI_TYPENAME,
    SHGFI_USEFILEATTRIBUTES, SHGetFileInfoW, SHGetImageList, SHIL_EXTRALARGE, SHIL_JUMBO,
    SHIL_LARGE, SHIL_SMALL, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY, SIIGBF_RESIZETOFIT,
};
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, HICON};
use windows::core::{HSTRING, Interface};
use wren::{MainThread, NativeView};

use crate::app::main_thread::MainOnce;

pub const SHOW_IN_FILE_MANAGER: &str = crate::app::strings::menus::download::SHOW_IN_EXPLORER;

// Shell's global system image list (SHGetFileInfoW / SHGetImageList) races
// when initialised concurrently from multiple threads.
static SHELL_IMAGE_LIST: Mutex<()> = Mutex::new(());

fn lock_shell() -> std::sync::MutexGuard<'static, ()> {
    SHELL_IMAGE_LIST
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

// Initialises STA COM for the current scope when not already initialised.
struct ComGuard(bool);

impl ComGuard {
    fn new() -> Option<ComGuard> {
        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        if hr == S_OK || hr == S_FALSE {
            Some(ComGuard(true))
        } else if hr == RPC_E_CHANGED_MODE {
            Some(ComGuard(false))
        } else {
            None
        }
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() };
        }
    }
}

pub fn file_thumbnail(
    path: &str,
    size: f64,
    scale: f64,
    done: impl FnOnce(Option<Vec<u8>>) + 'static,
) {
    if path.is_empty() || !Path::new(path).exists() {
        return done(None);
    }
    let px = pixel_size(size, scale);
    let path = path.to_owned();
    let done = MainOnce::new(done);
    std::thread::spawn(move || {
        let png = thumbnail_png(&path, px);
        let _ = wren::post_to_main_thread(move |_| {
            if let Some(done) = done.take() {
                done(png);
            }
        });
    });
}

pub fn drag_file(view: NativeView, path: &str, done: impl FnOnce() + 'static) {
    let Some(mt) = MainThread::get() else {
        return done();
    };
    let hwnd = HWND(view.as_ptr());
    let path = HSTRING::from(path);
    // The Shell's drag runs a message loop of its own until the drop, so it
    // waits until the page's call is over.
    // TODO: ask Wren Runtime for a call that drags a download, as Chrome's
    // `DragDownloadItem` does. Chromium runs no tasks of its own inside this
    // loop unless told to, which only Wren Runtime can do, so a page in Wren
    // may not take the drop.
    mt.later(move |_| {
        // Let go meanwhile: the drag would drop at once, on Wren itself.
        if unsafe { GetKeyState(VK_LBUTTON.0.into()) } < 0 {
            // The Shell gives the drag's source and its image. A copy or a
            // shortcut, as Chrome allows, and never a move.
            let _ = file_data(&path).and_then(|data| unsafe {
                SHDoDragDrop(
                    Some(hwnd),
                    &data,
                    None::<&IDropSource>,
                    DROPEFFECT_COPY | DROPEFFECT_LINK,
                )
            });
        }
        done();
    });
}

// A file as File Explorer puts it on the clipboard or in a drag.
fn file_data(path: &HSTRING) -> windows::core::Result<IDataObject> {
    unsafe {
        SHCreateItemFromParsingName::<_, _, IShellItem>(path, None)?
            .BindToHandler(None, &BHID_DataObject)
    }
}

pub fn file_type_icon(name: &str, size: f64, scale: f64) -> Option<Vec<u8>> {
    if name.is_empty() {
        return None;
    }
    let _guard = lock_shell();
    let _com = ComGuard::new()?;
    let px = pixel_size(size, scale);
    let mut info = SHFILEINFOW::default();
    let result = unsafe {
        SHGetFileInfoW(
            &HSTRING::from(name),
            FILE_ATTRIBUTE_NORMAL,
            Some(&mut info),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_USEFILEATTRIBUTES | SHGFI_SYSICONINDEX,
        )
    };
    if result == 0 {
        return None;
    }
    system_image_list_icon_png(info.iIcon, px)
}

pub fn file_kind(name: &str) -> Option<String> {
    // Match macOS: an extensionless filename has no file-type kind.
    Path::new(name).extension()?;
    let _com = ComGuard::new()?;
    let mut info = SHFILEINFOW::default();
    let result = unsafe {
        SHGetFileInfoW(
            &HSTRING::from(name),
            FILE_ATTRIBUTE_NORMAL,
            Some(&mut info),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_USEFILEATTRIBUTES | SHGFI_TYPENAME,
        )
    };
    if result == 0 {
        return None;
    }
    let len = info
        .szTypeName
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(info.szTypeName.len());
    let kind = String::from_utf16_lossy(&info.szTypeName[..len]);
    (!kind.is_empty()).then_some(kind)
}

pub fn is_file_in_use(error: &std::io::Error) -> bool {
    matches!(
        error.raw_os_error(),
        Some(code)
            if code == ERROR_SHARING_VIOLATION.0 as i32 || code == ERROR_LOCK_VIOLATION.0 as i32
    )
}

// High-resolution icon of an existing file (such as an installed app's
// executable), drawn at `size` points and `scale` pixels per point as a PNG.
pub(super) fn shell_file_icon(path: &Path, size: f64, scale: f64) -> Option<Vec<u8>> {
    let _guard = lock_shell();
    let _com = ComGuard::new()?;
    let px = pixel_size(size, scale);
    let wide = HSTRING::from(path);
    if let Ok(factory) =
        unsafe { SHCreateItemFromParsingName::<_, _, IShellItemImageFactory>(&wide, None) }
        && let Ok(hbitmap) = unsafe {
            factory.GetImage(
                SIZE {
                    cx: px as i32,
                    cy: px as i32,
                },
                SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK,
            )
        }
    {
        let png = hbitmap_to_png(hbitmap, Some(px));
        let _ = unsafe { DeleteObject(hbitmap.into()) };
        if png.is_some() {
            return png;
        }
    }
    let mut info = SHFILEINFOW::default();
    let result = unsafe {
        SHGetFileInfoW(
            &wide,
            FILE_ATTRIBUTE_NORMAL,
            Some(&mut info),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_SYSICONINDEX,
        )
    };
    if result == 0 {
        return None;
    }
    system_image_list_icon_png(info.iIcon, px)
}

// Decodes an image file (such as an MSIX package's PNG logo) and scales it
// to `size` points at `scale` pixels per point as a PNG.
pub(super) fn image_file_to_png(path: &Path, size: f64, scale: f64) -> Option<Vec<u8>> {
    let _com = ComGuard::new()?;
    let px = pixel_size(size, scale);
    let wic = wic_factory()?;
    let decoder = unsafe {
        wic.CreateDecoderFromFilename(
            &HSTRING::from(path),
            None,
            GENERIC_READ,
            WICDecodeMetadataCacheOnLoad,
        )
    }
    .ok()?;
    let frame = unsafe { decoder.GetFrame(0) }.ok()?;
    let source: IWICBitmapSource = frame.cast().ok()?;
    encode_source_png(&wic, &source, Some((px, px)))
}

fn pixel_size(size: f64, scale: f64) -> u32 {
    (size * scale).round().clamp(16.0, 512.0) as u32
}

fn thumbnail_png(path: &str, px: u32) -> Option<Vec<u8>> {
    let _com = ComGuard::new()?;
    let factory: IShellItemImageFactory =
        unsafe { SHCreateItemFromParsingName(&HSTRING::from(path), None) }.ok()?;
    let hbitmap = unsafe {
        factory.GetImage(
            SIZE {
                cx: px as i32,
                cy: px as i32,
            },
            SIIGBF_RESIZETOFIT,
        )
    }
    .ok()?;
    let png = hbitmap_to_png(hbitmap, None);
    let _ = unsafe { DeleteObject(hbitmap.into()) };
    png
}

fn wic_factory() -> Option<IWICImagingFactory> {
    unsafe { CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER) }.ok()
}

// Fetches `index` from the system image list sized for `px`. When SHIL_JUMBO
// (256x256) contains only a small icon stamped in its top-left corner, falls
// back to SHIL_EXTRALARGE (48x48) so the icon fills the frame cleanly.
fn system_image_list_icon_png(index: i32, px: u32) -> Option<Vec<u8>> {
    let list_id = if px > 48 {
        SHIL_JUMBO
    } else if px > 32 {
        SHIL_EXTRALARGE
    } else if px > 16 {
        SHIL_LARGE
    } else {
        SHIL_SMALL
    };
    let wic = wic_factory()?;
    let (source, w, h) = image_list_bitmap(&wic, list_id, index)?;
    if list_id == SHIL_JUMBO
        && is_top_left_stamped(&wic, &source, w, h)
        && let Some((fallback, _, _)) = image_list_bitmap(&wic, SHIL_EXTRALARGE, index)
    {
        return encode_source_png(&wic, &fallback, Some((px, px)));
    }
    encode_source_png(&wic, &source, Some((px, px)))
}

fn image_list_bitmap(
    wic: &IWICImagingFactory,
    list_id: u32,
    index: i32,
) -> Option<(IWICBitmapSource, u32, u32)> {
    let list: IImageList = unsafe { SHGetImageList(list_id as i32) }.ok()?;
    let hicon: HICON = unsafe { list.GetIcon(index, ILD_TRANSPARENT.0) }.ok()?;
    if hicon.is_invalid() {
        return None;
    }
    let bitmap = unsafe { wic.CreateBitmapFromHICON(hicon) }.ok();
    let _ = unsafe { DestroyIcon(hicon) };
    let bitmap = bitmap?;
    let mut w = 0u32;
    let mut h = 0u32;
    unsafe { bitmap.GetSize(&mut w, &mut h) }.ok()?;
    let source: IWICBitmapSource = bitmap.cast().ok()?;
    Some((source, w, h))
}

// True when a 256x256 SHIL_JUMBO image only has opaque pixels inside its
// top-left 64x64 quadrant (Windows stamps 32/48px icons there without scaling).
fn is_top_left_stamped(
    wic: &IWICImagingFactory,
    source: &IWICBitmapSource,
    w: u32,
    h: u32,
) -> bool {
    if w < 128 || h < 128 {
        return false;
    }
    let Some(bgra) = to_bgra_source(wic, source) else {
        return false;
    };
    let stride = w * 4;
    let mut pixels = vec![0u8; (stride * h) as usize];
    if unsafe { bgra.CopyPixels(std::ptr::null(), stride, &mut pixels) }.is_err() {
        return false;
    }
    let mut has_any = false;
    for y in 0..h {
        for x in 0..w {
            let alpha = pixels[((y * w + x) * 4 + 3) as usize];
            if alpha > 0 {
                if x >= 64 || y >= 64 {
                    return false;
                }
                has_any = true;
            }
        }
    }
    has_any
}

fn hbitmap_to_png(hbitmap: HBITMAP, target_px: Option<u32>) -> Option<Vec<u8>> {
    let mut bm = BITMAP::default();
    let read = unsafe {
        GetObjectW(
            hbitmap.into(),
            size_of::<BITMAP>() as i32,
            Some((&mut bm as *mut BITMAP).cast::<c_void>()),
        )
    };
    if read == 0 || bm.bmWidth <= 0 || bm.bmHeight <= 0 {
        return None;
    }
    let w = bm.bmWidth as u32;
    let h = bm.bmHeight as u32;
    let mut info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: bm.bmWidth,
            // Negative height requests a top-down DIB.
            biHeight: -bm.bmHeight,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let stride = w * 4;
    let mut pixels = vec![0u8; (stride * h) as usize];
    let hdc = unsafe { CreateCompatibleDC(None) };
    if hdc.is_invalid() {
        return None;
    }
    let scanlines = unsafe {
        GetDIBits(
            hdc,
            hbitmap,
            0,
            h,
            Some(pixels.as_mut_ptr().cast::<c_void>()),
            &mut info,
            DIB_RGB_COLORS,
        )
    };
    let _ = unsafe { DeleteDC(hdc) };
    if scanlines == 0 {
        return None;
    }

    // Shell thumbnails for opaque images often return a 32bpp DIB with every
    // alpha byte set to 0; treat those as opaque so they don't vanish.
    let has_alpha = bm.bmBitsPixel == 32 && pixels.as_chunks::<4>().0.iter().any(|px| px[3] != 0);
    let format = if has_alpha {
        GUID_WICPixelFormat32bppPBGRA
    } else {
        for px in pixels.as_chunks_mut::<4>().0 {
            px[3] = 255;
        }
        GUID_WICPixelFormat32bppBGRA
    };

    let wic = wic_factory()?;
    let bitmap = unsafe { wic.CreateBitmapFromMemory(w, h, &format, stride, &pixels) }.ok()?;
    let source: IWICBitmapSource = bitmap.cast().ok()?;
    let size = target_px.map(|px| fit_within(w, h, px));
    encode_source_png(&wic, &source, size)
}

fn fit_within(w: u32, h: u32, max: u32) -> (u32, u32) {
    if w == h {
        return (max, max);
    }
    let scale = f64::from(max) / f64::from(w.max(h));
    (
        (f64::from(w) * scale).round().max(1.0) as u32,
        (f64::from(h) * scale).round().max(1.0) as u32,
    )
}

fn to_bgra_source(wic: &IWICImagingFactory, source: &IWICBitmapSource) -> Option<IWICBitmapSource> {
    let converter = unsafe { wic.CreateFormatConverter() }.ok()?;
    unsafe {
        converter.Initialize(
            source,
            &GUID_WICPixelFormat32bppBGRA,
            WICBitmapDitherTypeNone,
            None,
            0.0,
            WICBitmapPaletteTypeCustom,
        )
    }
    .ok()?;
    converter.cast().ok()
}

fn encode_source_png(
    wic: &IWICImagingFactory,
    source: &IWICBitmapSource,
    target_size: Option<(u32, u32)>,
) -> Option<Vec<u8>> {
    let mut source = to_bgra_source(wic, source)?;
    let (mut w, mut h) = (0u32, 0u32);
    unsafe { source.GetSize(&mut w, &mut h) }.ok()?;
    if let Some((tw, th)) = target_size
        && (tw != w || th != h)
    {
        let scaler = unsafe { wic.CreateBitmapScaler() }.ok()?;
        unsafe { scaler.Initialize(&source, tw, th, WICBitmapInterpolationModeHighQualityCubic) }
            .ok()?;
        source = scaler.cast().ok()?;
        w = tw;
        h = th;
    }

    let stream = unsafe { SHCreateMemStream(None) }?;
    let encoder = unsafe { wic.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null()) }.ok()?;
    unsafe { encoder.Initialize(&stream, WICBitmapEncoderNoCache) }.ok()?;
    let mut frame = None;
    let mut props = None;
    unsafe { encoder.CreateNewFrame(&mut frame, &mut props) }.ok()?;
    let frame = frame?;
    unsafe { frame.Initialize(props.as_ref()) }.ok()?;
    unsafe { frame.SetSize(w, h) }.ok()?;
    let mut format = GUID_WICPixelFormat32bppBGRA;
    unsafe { frame.SetPixelFormat(&mut format) }.ok()?;
    unsafe { frame.WriteSource(&source, std::ptr::null()) }.ok()?;
    unsafe { frame.Commit() }.ok()?;
    unsafe { encoder.Commit() }.ok()?;

    let mut stat = STATSTG::default();
    unsafe { stream.Stat(&mut stat, STATFLAG_NONAME) }.ok()?;
    let byte_len = u32::try_from(stat.cbSize).ok()?;
    let len = usize::try_from(byte_len).ok()?;
    if len == 0 {
        return None;
    }
    unsafe { stream.Seek(0, STREAM_SEEK_SET, None) }.ok()?;
    let mut out = vec![0u8; len];
    let mut read = 0u32;
    let hr = unsafe { stream.Read(out.as_mut_ptr().cast::<c_void>(), byte_len, Some(&mut read)) };
    if hr.is_err() {
        return None;
    }
    out.truncate(read as usize);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
        if bytes.len() < 24 || &bytes[..8] != b"\x89PNG\r\n\x1a\n" {
            return None;
        }
        let w = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
        let h = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
        Some((w, h))
    }

    #[test]
    fn names_known_file_kinds_and_skips_extensionless() {
        assert!(file_kind("notes.txt").is_some_and(|kind| !kind.is_empty()));
        assert!(file_kind("photo.png").is_some_and(|kind| !kind.is_empty()));
        assert_eq!(file_kind("README"), None);
    }

    #[test]
    fn detects_windows_sharing_and_lock_violations() {
        assert!(is_file_in_use(&std::io::Error::from_raw_os_error(
            ERROR_SHARING_VIOLATION.0 as i32
        )));
        assert!(is_file_in_use(&std::io::Error::from_raw_os_error(
            ERROR_LOCK_VIOLATION.0 as i32
        )));
        assert!(!is_file_in_use(&std::io::Error::from(
            std::io::ErrorKind::NotFound
        )));
    }

    #[test]
    fn draws_file_type_icons_at_requested_pixel_size() {
        let small = file_type_icon("report.pdf", 40.0, 2.0).expect("80px icon PNG");
        assert_eq!(png_dimensions(&small), Some((80, 80)));

        let large = file_type_icon("notes.txt", 112.0, 2.0).expect("224px icon PNG");
        assert_eq!(png_dimensions(&large), Some((224, 224)));
    }

    #[test]
    fn draws_thumbnail_for_existing_png_file() {
        let icon = file_type_icon("photo.png", 64.0, 1.0).expect("seed PNG");
        let mut nonce = [0u8; 8];
        getrandom::fill(&mut nonce).unwrap();
        let hex: String = nonce.iter().map(|b| format!("{b:02x}")).collect();
        let path = std::env::temp_dir().join(format!("wren-thumb-test-{hex}.png"));
        std::fs::write(&path, &icon).unwrap();

        let thumb = thumbnail_png(&path.to_string_lossy(), 80);
        let _ = std::fs::remove_file(&path);
        let thumb = thumb.expect("thumbnail PNG for existing file");
        let (w, h) = png_dimensions(&thumb).expect("valid PNG header");
        assert!(w > 0 && w <= 80 && h > 0 && h <= 80);
    }
}
