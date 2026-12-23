// Files as the platform's file manager shows them: their thumbnails, icons
// and kinds, and dragging one to another app.

use wren::NativeView;

use super::current;

/// A file's thumbnail as the platform's file manager draws it, `size`
/// points square at `scale` pixels per point, as a PNG: a picture's, a
/// document's first page, or else the file's icon. `done` has it later,
/// on the main thread; None if the file is gone or the platform drew none.
pub fn file_thumbnail(
    path: &str,
    size: f64,
    scale: f64,
    done: impl FnOnce(Option<Vec<u8>>) + 'static,
) {
    current::files::file_thumbnail(path, size, scale, done)
}

/// Drags the file at `path` out of `view`, under the pointer, to another app,
/// which may move it where the platform's drags do: for a press in `view` that
/// has become a drag, while its button is down. `done` runs on the main thread
/// once the drag is over, or at once if none began, as when the button is
/// already up.
pub fn drag_file(view: NativeView, path: &str, done: impl FnOnce() + 'static) {
    current::files::drag_file(view, path, done)
}

/// The icon the platform's file manager shows for a file named `name`,
/// whether or not there is one: its type's, by its extension. `size` is
/// in points, drawn at `scale` pixels per point, as a PNG.
pub fn file_type_icon(name: &str, size: f64, scale: f64) -> Option<Vec<u8>> {
    current::files::file_type_icon(name, size, scale)
}

/// The kind of a file named `name`, as the platform's file manager says it,
/// by its extension: "PDF document". None for a name it has no kind for.
pub fn file_kind(name: &str) -> Option<String> {
    current::files::file_kind(name)
}

/// Whether `error` failed because another process holds the file exclusively
/// open (such as Windows' `ERROR_SHARING_VIOLATION` or `ERROR_LOCK_VIOLATION`).
pub fn is_file_in_use(error: &std::io::Error) -> bool {
    current::files::is_file_in_use(error)
}

/// "Show in Finder", as the platform names its file manager.
pub const SHOW_IN_FILE_MANAGER: &str = current::files::SHOW_IN_FILE_MANAGER;
