// Pictures of tabs' pages (tabs/previews.rs takes them), served to the page as images on the app's scheme, as icons.rs
// serves icons. A tab keeps its latest picture, each under an ID of its
// own, so the page never draws one it kept from before; the tab left
// longest ago loses its picture once `CAPACITY` tabs have one.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

use wren::{SchemeFailure, SchemeResponse};

/// Where the UI page's previews are, under its host: a preview's ID follows
/// it.
pub const PATH: &str = "previews/";

/// How many tabs' pictures are kept: each is a small JPEG.
const CAPACITY: usize = 100;

struct Preview {
    tab: i32,
    name: String,
    jpeg: Vec<u8>,
    /// The tab's page has changed since (`mark_stale`).
    stale: bool,
}

#[derive(Default)]
struct Store {
    // Oldest first.
    previews: RefCell<VecDeque<Preview>>,
    next_id: Cell<u64>,
}

/// The tab previews kept for the UI page, shared between `Pages` and the
/// scheme handler.
#[derive(Clone, Default)]
pub struct Previews(Rc<Store>);

impl Previews {
    /// Keeps `jpeg` as the picture of tab `tab`, in place of the one it had,
    /// and answers the ID the page asks for it by, at `PATH`.
    pub fn keep(&self, tab: i32, jpeg: Vec<u8>) -> String {
        let number = self.0.next_id.replace(self.0.next_id.get() + 1);
        let name = format!("{tab}-{number}");
        let mut previews = self.0.previews.borrow_mut();
        previews.retain(|preview| preview.tab != tab);
        previews.push_back(Preview {
            tab,
            name: name.clone(),
            jpeg,
            stale: false,
        });
        while previews.len() > CAPACITY {
            previews.pop_front();
        }
        name
    }

    /// The ID the page asks for tab `tab`'s picture by, at `PATH`, if it has
    /// one, and whether it is still the page as it is.
    pub fn of(&self, tab: i32) -> Option<(String, bool)> {
        self.0
            .previews
            .borrow()
            .iter()
            .find(|preview| preview.tab == tab)
            .map(|preview| (preview.name.clone(), !preview.stale))
    }

    /// Notes that tab `tab`'s page has changed since its picture was taken.
    pub fn mark_stale(&self, tab: i32) {
        if let Some(preview) = self
            .0
            .previews
            .borrow_mut()
            .iter_mut()
            .find(|preview| preview.tab == tab)
        {
            preview.stale = true;
        }
    }

    /// The answer to a request for the preview with ID `name`.
    pub fn serve(&self, name: &str) -> SchemeResponse {
        let jpeg = self
            .0
            .previews
            .borrow()
            .iter()
            .find(|preview| preview.name == name)
            .map(|preview| preview.jpeg.clone());
        match jpeg {
            Some(jpeg) => SchemeResponse::data(jpeg, "image/jpeg"),
            None => SchemeResponse::Failure(SchemeFailure::NotFound),
        }
    }
}
