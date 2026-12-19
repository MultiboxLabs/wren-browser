// What stands for a download's file: its thumbnail once it is done, as the
// platform's file manager draws it, or else its type's icon. Each is drawn
// once, and served to the page by an icon's ID (pages/icons.rs).

use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::rc::Rc;
use std::time::SystemTime;

use wren::{Download, DownloadStatus};

use crate::app::State;
use crate::pages::icons::Icons;
use crate::platform;

/// How large it is drawn, in points: as the shelf shows it.
const SIZE: f64 = 40.0;

/// Pixels per point it is drawn at, for Retina displays.
const SCALE: f64 = 2.0;

// A file, by its path and when it was last changed.
type FileAsIs = (String, Option<SystemTime>);

/// Cached thumbnails and file-type icons for downloads.
#[derive(Clone, Default)]
pub(crate) struct Thumbnails(Rc<Inner>);

#[derive(Default)]
struct Inner {
    // Each file's thumbnail as it was when drawn, and each type's icon by
    // its extension; either is the ID its PNG is served at, or None for
    // none.
    thumbnails: RefCell<HashMap<FileAsIs, Option<String>>>,
    type_icons: RefCell<HashMap<String, Option<String>>>,
}

/// The ID `download`'s thumbnail is served at, for `done`: its file's, once
/// it is done and still there, or else its type's icon. None for neither.
pub fn thumbnail(state: &State, download: Download, done: impl FnOnce(Option<String>) + 'static) {
    let icons = &state.pages.icons;
    let cache = &state.downloads.thumbnails;
    let Ok(info) = download.info() else {
        return done(None);
    };
    let name = info.file_name;
    let has_file = info.state.status == DownloadStatus::Done && !info.state.file_removed;
    if !has_file {
        return done(type_icon(cache, icons, &name));
    }
    let path = info.path;
    let modified = fs::metadata(&path).and_then(|meta| meta.modified()).ok();
    let key = (path.clone(), modified);
    if let Some(known) = cache.0.thumbnails.borrow().get(&key).cloned() {
        return done(known.or_else(|| type_icon(cache, icons, &name)));
    }
    let icons = icons.clone();
    let cache = cache.clone();
    platform::file_thumbnail(&path, SIZE, SCALE, move |png| {
        let thumbnail = png.map(|png| icons.id(png));
        cache
            .0
            .thumbnails
            .borrow_mut()
            .insert(key, thumbnail.clone());
        done(thumbnail.or_else(|| type_icon(&cache, &icons, &name)));
    });
}

// The icon of the file's type, by its name's extension.
fn type_icon(cache: &Thumbnails, icons: &Icons, name: &str) -> Option<String> {
    let extension = Path::new(name)
        .extension()
        .map(|extension| extension.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    cache
        .0
        .type_icons
        .borrow_mut()
        .entry(extension)
        .or_insert_with(|| platform::file_type_icon(name, SIZE, SCALE).map(|png| icons.id(png)))
        .clone()
}
