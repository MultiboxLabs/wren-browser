// macOS's side of platform/files.rs: Quick Look draws a file's thumbnail, as
// the Finder shows it, and NSWorkspace a file type's icon.

use std::path::Path;
use std::ptr::NonNull;
use std::sync::Mutex;

use block2::RcBlock;
use objc2::AllocAnyThread;
use objc2::rc::Retained;
use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSImage, NSWorkspace};
use objc2_core_graphics::CGImage;
use objc2_foundation::{NSDictionary, NSError, NSPoint, NSRect, NSSize, NSString, NSURL};
use objc2_quick_look_thumbnailing::{
    QLThumbnailGenerationRequest, QLThumbnailGenerationRequestRepresentationTypes,
    QLThumbnailGenerator, QLThumbnailRepresentation,
};
use objc2_uniform_type_identifiers::UTType;

use crate::app::main_thread::MainOnce;

pub fn file_thumbnail(
    path: &str,
    size: f64,
    scale: f64,
    done: impl FnOnce(Option<Vec<u8>>) + 'static,
) {
    if path.is_empty() || !Path::new(path).exists() {
        return done(None);
    }
    let done = Mutex::new(Some(MainOnce::new(done)));
    let url = NSURL::fileURLWithPath(&NSString::from_str(path));
    let request = unsafe {
        QLThumbnailGenerationRequest::initWithFileAtURL_size_scale_representationTypes(
            QLThumbnailGenerationRequest::alloc(),
            &url,
            NSSize::new(size, size),
            scale,
            QLThumbnailGenerationRequestRepresentationTypes::All,
        )
    };
    // On a queue of Quick Look's: the PNG is made there, and only it comes
    // back to the main thread.
    let handler = RcBlock::new(
        move |representation: *mut QLThumbnailRepresentation, _: *mut NSError| {
            let Some(done) = done.lock().ok().and_then(|mut slot| slot.take()) else {
                return;
            };
            let png = NonNull::new(representation)
                .and_then(|representation| png(&*unsafe { representation.as_ref().CGImage() }));
            let _ = wren::post_to_main_thread(move |_| {
                if let Some(done) = done.take() {
                    done(png);
                }
            });
        },
    );
    unsafe {
        QLThumbnailGenerator::sharedGenerator()
            .generateBestRepresentationForRequest_completionHandler(&request, &handler);
    }
}

pub fn file_type_icon(name: &str, size: f64, scale: f64) -> Option<Vec<u8>> {
    let kind = type_of(name)?;
    let icon = NSWorkspace::sharedWorkspace().iconForContentType(&kind);
    image_png(&icon, size, scale)
}

pub fn file_kind(name: &str) -> Option<String> {
    let kind = type_of(name)?;
    // One the system does not know is dynamic, and named for no kind.
    if kind.isDynamic() {
        return None;
    }
    Some(kind.localizedDescription()?.to_string())
}

// macOS file locks are advisory, so opening a file never fails with a
// mandatory sharing violation.
pub fn is_file_in_use(_error: &std::io::Error) -> bool {
    false
}

// The type of a file named `name`, by its extension, as the Finder has it.
fn type_of(name: &str) -> Option<Retained<UTType>> {
    let extension = Path::new(name).extension()?.to_str()?;
    UTType::typeWithFilenameExtension(&NSString::from_str(extension))
}

// An image drawn at `size` points and `scale` pixels per point, as a PNG;
// installed_apps.rs draws apps' icons so.
pub(super) fn image_png(image: &NSImage, size: f64, scale: f64) -> Option<Vec<u8>> {
    let mut rect = NSRect::new(NSPoint::ZERO, NSSize::new(size * scale, size * scale));
    let cg = unsafe { image.CGImageForProposedRect_context_hints(&mut rect, None, None) }?;
    png(&cg)
}

fn png(image: &CGImage) -> Option<Vec<u8>> {
    let rep = NSBitmapImageRep::initWithCGImage(NSBitmapImageRep::alloc(), image);
    let data = unsafe {
        rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
    }?;
    Some(data.to_vec())
}

pub const SHOW_IN_FILE_MANAGER: &str = crate::app::strings::menus::download::SHOW_IN_FINDER;
