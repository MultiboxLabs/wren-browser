// The images the UI page draws of its tabs, served to it on the app's scheme,
// as icons.rs serves icons: a picture of each tab's page (tabs/previews.rs
// takes them), and the artwork of what each plays (features/tabs/media.rs
// reads it). A tab keeps its latest image of a kind, each under an ID of its
// own, so the page never draws one it kept from before; the tab given one
// longest ago loses it once as many tabs as the store has room for have one.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

use wren::{SchemeFailure, SchemeResponse};

/// Where the UI page's tab previews are, under its host: an ID follows it.
pub const PREVIEWS_PATH: &str = "previews/";

/// Where the artwork of its tabs' media is, as `PREVIEWS_PATH`.
pub const ARTWORK_PATH: &str = "artwork/";

struct Image {
    tab: i32,
    name: String,
    data: Vec<u8>,
    /// What it shows has changed since (`mark_stale`).
    stale: bool,
}

struct Store {
    mime_type: &'static str,
    /// How many tabs' images are kept.
    capacity: usize,
    // Oldest first.
    images: RefCell<VecDeque<Image>>,
    next_id: Cell<u64>,
}

/// One kind of image kept for the UI page's tabs, shared between `Pages` and
/// the scheme handler.
#[derive(Clone)]
pub struct TabImages(Rc<Store>);

impl TabImages {
    /// Pictures of the tabs' pages, each a small JPEG.
    pub fn previews() -> TabImages {
        TabImages::new("image/jpeg", 100)
    }

    /// The artwork of the tabs' media, each a PNG of up to 512 pixels or so,
    /// so fewer are kept.
    pub fn artwork() -> TabImages {
        TabImages::new("image/png", 20)
    }

    fn new(mime_type: &'static str, capacity: usize) -> TabImages {
        TabImages(Rc::new(Store {
            mime_type,
            capacity,
            images: RefCell::default(),
            next_id: Cell::default(),
        }))
    }

    /// Keeps `data` as the image of tab `tab`, in place of the one it had,
    /// and answers the ID the page asks for it by, at its path. The same
    /// image again keeps its ID, so the page doesn't load it anew.
    pub fn keep(&self, tab: i32, data: Vec<u8>) -> String {
        let mut images = self.0.images.borrow_mut();
        let kept = images
            .iter()
            .position(|image| image.tab == tab)
            .and_then(|at| images.remove(at));
        let name = match kept {
            Some(kept) if kept.data == data => kept.name,
            _ => {
                let number = self.0.next_id.replace(self.0.next_id.get() + 1);
                format!("{tab}-{number}")
            }
        };
        images.push_back(Image {
            tab,
            name: name.clone(),
            data,
            stale: false,
        });
        while images.len() > self.0.capacity {
            images.pop_front();
        }
        name
    }

    /// The ID the page asks for tab `tab`'s image by, at its path, if it has
    /// one, and whether it is still what it shows as it is.
    pub fn of(&self, tab: i32) -> Option<(String, bool)> {
        self.0
            .images
            .borrow()
            .iter()
            .find(|image| image.tab == tab)
            .map(|image| (image.name.clone(), !image.stale))
    }

    /// Notes that what tab `tab`'s image shows has changed since.
    pub fn mark_stale(&self, tab: i32) {
        if let Some(image) = self
            .0
            .images
            .borrow_mut()
            .iter_mut()
            .find(|image| image.tab == tab)
        {
            image.stale = true;
        }
    }

    /// Drops tab `tab`'s image, if one is kept (as when the tab closes).
    #[cfg_attr(not(test), expect(dead_code, reason = "wired in Stage 4"))]
    pub fn forget(&self, tab: i32) {
        self.0.images.borrow_mut().retain(|image| image.tab != tab);
    }

    /// The answer to a request for the image with ID `name`.
    pub fn serve(&self, name: &str) -> SchemeResponse {
        let data = self
            .0
            .images
            .borrow()
            .iter()
            .find(|image| image.name == name)
            .map(|image| image.data.clone());
        match data {
            Some(data) => SchemeResponse::data(data, self.0.mime_type),
            None => SchemeResponse::Failure(SchemeFailure::NotFound),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tab_keeps_one_image_and_the_same_one_keeps_its_id() {
        let images = TabImages::new("image/png", 2);
        let first = images.keep(1, vec![1]);
        images.mark_stale(1);
        assert_eq!(images.of(1), Some((first.clone(), false)));
        assert_eq!(images.keep(1, vec![1]), first);
        assert_eq!(images.of(1), Some((first.clone(), true)));
        assert_ne!(images.keep(1, vec![2]), first);
    }

    #[test]
    fn the_oldest_image_goes_once_there_is_no_room() {
        let images = TabImages::new("image/png", 2);
        for tab in 1..=3 {
            images.keep(tab, vec![0]);
        }
        assert_eq!(images.of(1), None);
        assert!(images.of(2).is_some() && images.of(3).is_some());
    }

    #[test]
    fn forgetting_a_tab_drops_its_image() {
        let images = TabImages::new("image/png", 2);
        let id = images.keep(1, vec![1, 2]);
        let other = images.keep(2, vec![3, 4]);
        images.forget(1);
        assert_eq!(images.of(1), None);
        assert!(matches!(
            images.serve(&id),
            SchemeResponse::Failure(SchemeFailure::NotFound)
        ));
        assert_eq!(images.of(2), Some((other, true)));
    }
}
