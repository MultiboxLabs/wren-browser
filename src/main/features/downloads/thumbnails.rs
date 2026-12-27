// What stands for a download's file: its thumbnail once it is done, as the
// platform's file manager draws it, or else its type's icon. Each is drawn
// once, and served to the page by an icon's ID (pages/icons.rs).

use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::fs;
use std::hash::Hash;
use std::rc::Rc;
use std::time::SystemTime;

use wren::Download;

use crate::app::State;
use crate::pages::icons::Icons;
use crate::platform;

/// How large it is drawn, in points: as the shelf shows it.
const SIZE: f64 = 40.0;

/// Pixels per point it is drawn at, for Retina displays.
const SCALE: f64 = 2.0;

/// Maximum cached per-file thumbnails kept in memory (oldest evicted first).
const MAX_THUMBNAILS: usize = 512;

/// Maximum cached file-type icons kept in memory (oldest evicted first).
const MAX_TYPE_ICONS: usize = 256;

// A file, by its path and when it was last changed.
type FileAsIs = (String, Option<SystemTime>);

/// Simple FIFO-bounded map so thumbnail and file-type caches cannot grow
/// unbounded over long sessions.
struct BoundedCache<K, V> {
    entries: HashMap<K, V>,
    order: VecDeque<K>,
    capacity: usize,
}

impl<K: Eq + Hash + Clone, V> BoundedCache<K, V> {
    fn new(capacity: usize) -> Self {
        Self {
            entries: HashMap::new(),
            order: VecDeque::new(),
            capacity,
        }
    }

    fn get(&self, key: &K) -> Option<&V> {
        self.entries.get(key)
    }

    fn insert(&mut self, key: K, value: V) {
        if !self.entries.contains_key(&key) {
            while self.entries.len() >= self.capacity {
                let Some(oldest) = self.order.pop_front() else {
                    break;
                };
                self.entries.remove(&oldest);
            }
            self.order.push_back(key.clone());
        }
        self.entries.insert(key, value);
    }
}

/// Cached thumbnails and file-type icons for downloads.
#[derive(Clone)]
pub(crate) struct Thumbnails(Rc<Inner>);

impl Default for Thumbnails {
    fn default() -> Self {
        Self(Rc::new(Inner {
            thumbnails: RefCell::new(BoundedCache::new(MAX_THUMBNAILS)),
            type_icons: RefCell::new(BoundedCache::new(MAX_TYPE_ICONS)),
        }))
    }
}

struct Inner {
    // Each file's thumbnail as it was when drawn, and each type's icon by
    // its extension; either is the ID its PNG is served at, or None for
    // none.
    thumbnails: RefCell<BoundedCache<FileAsIs, Option<String>>>,
    type_icons: RefCell<BoundedCache<String, Option<String>>>,
}

/// The ID `download`'s thumbnail is served at, for `done`: its file's, once
/// it is done and still there, or else its type's icon. None for neither.
pub fn thumbnail(state: &State, download: Download, done: impl FnOnce(Option<String>) + 'static) {
    let icons = &state.pages.icons;
    let cache = &state.downloads.thumbnails;
    let Ok(info) = download.info() else {
        return done(None);
    };
    let Some(path) = super::file(&info).map(str::to_owned) else {
        return done(type_icon(cache, icons, &info.file_name));
    };
    let name = info.file_name;
    let modified = fs::metadata(&path).and_then(|meta| meta.modified()).ok();
    let key = (path.clone(), modified);
    let known = cache.0.thumbnails.borrow().get(&key).cloned();
    if let Some(known) = known
        && known.as_deref().is_none_or(|id| icons.contains(id))
    {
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
    let extension = super::extension_of(name);
    let known = cache.0.type_icons.borrow().get(&extension).cloned();
    if let Some(known) = known
        && known.as_deref().is_none_or(|id| icons.contains(id))
    {
        return known;
    }
    let icon = platform::file_type_icon(name, SIZE, SCALE).map(|png| icons.id(png));
    cache
        .0
        .type_icons
        .borrow_mut()
        .insert(extension, icon.clone());
    icon
}

#[cfg(test)]
mod tests {
    use super::BoundedCache;

    #[test]
    fn bounded_cache_evicts_oldest_and_updates_in_place() {
        let mut cache = BoundedCache::new(2);
        cache.insert("a", 1);
        cache.insert("b", 2);
        assert_eq!(cache.get(&"a"), Some(&1));
        assert_eq!(cache.get(&"b"), Some(&2));

        // Updating an existing key does not evict or grow the queue.
        cache.insert("a", 10);
        assert_eq!(cache.get(&"a"), Some(&10));
        assert_eq!(cache.get(&"b"), Some(&2));

        // Inserting a third key evicts the oldest ("a").
        cache.insert("c", 3);
        assert_eq!(cache.get(&"a"), None);
        assert_eq!(cache.get(&"b"), Some(&2));
        assert_eq!(cache.get(&"c"), Some(&3));
    }
}
