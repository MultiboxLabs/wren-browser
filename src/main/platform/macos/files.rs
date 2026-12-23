// macOS's side of platform/files.rs: Quick Look draws a file's thumbnail, as
// the Finder shows it, NSWorkspace a file type's icon, and an AppKit dragging
// session takes a file to another app.

use std::cell::RefCell;
use std::path::Path;
use std::ptr::NonNull;
use std::sync::Mutex;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{
    AllocAnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send,
};
use objc2_app_kit::{
    NSBitmapImageFileType, NSBitmapImageRep, NSDragOperation, NSDraggingContext, NSDraggingItem,
    NSDraggingSession, NSDraggingSource, NSEvent, NSEventModifierFlags, NSEventType, NSImage,
    NSView, NSWorkspace,
};
use objc2_core_graphics::CGImage;
use objc2_foundation::{
    NSArray, NSDictionary, NSError, NSPoint, NSProcessInfo, NSRect, NSSize, NSString, NSURL,
};
use objc2_quick_look_thumbnailing::{
    QLThumbnailGenerationRequest, QLThumbnailGenerationRequestRepresentationTypes,
    QLThumbnailGenerator, QLThumbnailRepresentation,
};
use objc2_uniform_type_identifiers::UTType;
use wren::NativeView;

use crate::app::main_thread::MainOnce;

/// How large the icon under the pointer is as a file is dragged, in points.
const DRAG_ICON_SIZE: f64 = 48.0;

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

pub fn drag_file(view: NativeView, path: &str, done: impl FnOnce() + 'static) {
    let view = unsafe { Retained::retain(view.as_ptr().cast::<NSView>()) };
    let (Some(view), Some(mtm)) = (view, MainThreadMarker::new()) else {
        return done();
    };
    // Let go before the page's call came: a session begun now would stick to
    // the pointer until the next click.
    let left_down = NSEvent::pressedMouseButtons() & 1 != 0;
    let Some(window) = view.window().filter(|_| left_down) else {
        return done();
    };
    // The session needs the mouse event it is for. The one that began the
    // drag went to Chromium, and is over by now, so this stands for it.
    let at = window.mouseLocationOutsideOfEventStream();
    let event = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
        NSEventType::LeftMouseDragged,
        at,
        NSEventModifierFlags::empty(),
        NSProcessInfo::processInfo().systemUptime(),
        window.windowNumber(),
        None,
        0,
        1,
        1.0,
    );
    let Some(event) = event else {
        return done();
    };
    let path = NSString::from_str(path);
    let url = NSURL::fileURLWithPath(&path);
    let item = NSDraggingItem::initWithPasteboardWriter(
        NSDraggingItem::alloc(),
        ProtocolObject::from_ref(&*url),
    );
    let at = view.convertPoint_fromView(at, None);
    let half = DRAG_ICON_SIZE / 2.0;
    let frame = NSRect::new(
        NSPoint::new(at.x - half, at.y - half),
        NSSize::new(DRAG_ICON_SIZE, DRAG_ICON_SIZE),
    );
    let icon = NSWorkspace::sharedWorkspace().iconForFile(&path);
    // SAFETY: an NSImage is among the contents a dragging item takes.
    unsafe { item.setDraggingFrame_contents(frame, Some(&icon)) };
    let source = FileDrag::new(mtm, Box::new(done));
    view.beginDraggingSessionWithItems_event_source(
        &NSArray::from_retained_slice(&[item]),
        &event,
        ProtocolObject::from_ref(&*source),
    );
}

struct Dragging {
    done: RefCell<Option<Box<dyn FnOnce()>>>,
    // Itself, until the drag ends: nothing else keeps a session's source.
    kept: RefCell<Option<Retained<FileDrag>>>,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and FileDrag does
    // not implement Drop.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "WrenFileDrag"]
    #[ivars = Dragging]
    struct FileDrag;

    unsafe impl NSObjectProtocol for FileDrag {}

    unsafe impl NSDraggingSource for FileDrag {
        // Any, as Chrome allows: what takes the file chooses, and the Finder
        // moves it on the same disk, as it does a file of its own.
        #[unsafe(method(draggingSession:sourceOperationMaskForDraggingContext:))]
        fn operations(
            &self,
            _session: &NSDraggingSession,
            _context: NSDraggingContext,
        ) -> NSDragOperation {
            NSDragOperation::Every
        }

        #[unsafe(method(draggingSession:endedAtPoint:operation:))]
        fn ended(&self, _session: &NSDraggingSession, _at: NSPoint, _operation: NSDragOperation) {
            let _kept = self.ivars().kept.take();
            if let Some(done) = self.ivars().done.take() {
                done();
            }
        }
    }
);

impl FileDrag {
    fn new(mtm: MainThreadMarker, done: Box<dyn FnOnce()>) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Dragging {
            done: RefCell::new(Some(done)),
            kept: RefCell::default(),
        });
        let this: Retained<Self> = unsafe { msg_send![super(this), init] };
        this.ivars().kept.replace(Some(this.clone()));
        this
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
