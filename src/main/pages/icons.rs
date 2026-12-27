// The icons Chromium draws for the page (a tab's favicon, an extension's
// button, a toast's icon), served to it as images on the app's scheme: the
// page gets an ID, not the PNG, which would cross to it in every message.
//
// An icon's ID is made from its bytes, so it always names the same image
// and the page may keep it for as long as it likes. The PNGs wait here, from
// the message that names them to the request that fetches them.

use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, VecDeque};
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use wren::{SchemeFailure, SchemeResponse};

/// Where the UI page's icons are, under its host: an icon's ID follows it.
pub const PATH: &str = "icons/";

/// How many icons are kept. The least recently used go first: an ID that
/// outlives its icon fails to load until the app names the icon again.
const CAPACITY: usize = 4096;

struct Store {
    capacity: usize,
    by_name: HashMap<String, Vec<u8>>,
    // By recency of use, least recently used first.
    order: VecDeque<String>,
}

impl Default for Store {
    fn default() -> Self {
        Self {
            capacity: CAPACITY,
            by_name: HashMap::new(),
            order: VecDeque::new(),
        }
    }
}

impl Store {
    fn touch(&mut self, name: &str) {
        if let Some(at) = self.order.iter().position(|entry| entry == name)
            && let Some(moved) = self.order.remove(at)
        {
            self.order.push_back(moved);
        }
    }

    fn insert_with_hash(&mut self, hash: u64, png: Vec<u8>) -> String {
        let base = format!("{hash:016x}");
        let mut suffix = 0u64;
        loop {
            let candidate = if suffix == 0 {
                base.clone()
            } else {
                format!("{base}-{suffix}")
            };
            match self.by_name.get(&candidate) {
                Some(existing) if *existing == png => {
                    self.touch(&candidate);
                    return candidate;
                }
                Some(_) => {
                    suffix += 1;
                }
                None => {
                    self.order.push_back(candidate.clone());
                    self.by_name.insert(candidate.clone(), png);
                    while self.order.len() > self.capacity {
                        if let Some(oldest) = self.order.pop_front() {
                            self.by_name.remove(&oldest);
                        }
                    }
                    return candidate;
                }
            }
        }
    }
}

/// The PNG icons kept for the app's pages, shared between `Pages` and the
/// scheme handler.
#[derive(Clone, Default)]
pub struct Icons(Rc<RefCell<Store>>);

impl Icons {
    /// The ID the page asks for `png` by, at `PATH` (`iconUrl`, in
    /// ipc/icons.ts). It is kept for the request.
    pub fn id(&self, png: Vec<u8>) -> String {
        let mut hasher = DefaultHasher::new();
        png.hash(&mut hasher);
        self.0.borrow_mut().insert_with_hash(hasher.finish(), png)
    }

    /// Whether the store still holds the icon with ID `id`.
    pub fn contains(&self, id: &str) -> bool {
        self.0.borrow().by_name.contains_key(id)
    }

    #[cfg(test)]
    pub(crate) fn with_capacity(capacity: usize) -> Icons {
        Icons(Rc::new(RefCell::new(Store {
            capacity,
            by_name: HashMap::new(),
            order: VecDeque::new(),
        })))
    }

    /// The answer to a request for the icon with ID `name`.
    pub fn serve(&self, name: &str) -> SchemeResponse {
        let mut icons = self.0.borrow_mut();
        match icons.by_name.get(name).cloned() {
            Some(png) => {
                icons.touch(name);
                SchemeResponse::data(png, "image/png")
            }
            None => SchemeResponse::Failure(SchemeFailure::NotFound),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_capacity(capacity: usize) -> Icons {
        Icons(Rc::new(RefCell::new(Store {
            capacity,
            by_name: HashMap::new(),
            order: VecDeque::new(),
        })))
    }

    #[test]
    fn evicts_least_recently_used_icon() {
        let icons = with_capacity(2);
        let a = icons.id(vec![1]);
        let b = icons.id(vec![2]);
        // Re-inserting `a` refreshes its recency, so `b` is evicted next.
        assert_eq!(icons.id(vec![1]), a);
        let c = icons.id(vec![3]);
        assert!(icons.contains(&a));
        assert!(!icons.contains(&b));
        assert!(icons.contains(&c));

        // Serving `a` refreshes its recency too, so `c` is evicted next.
        assert!(matches!(icons.serve(&a), SchemeResponse::Data { .. }));
        let d = icons.id(vec![4]);
        assert!(icons.contains(&a));
        assert!(!icons.contains(&c));
        assert!(icons.contains(&d));
    }

    #[test]
    fn hash_collision_keeps_distinct_icons() {
        let icons = with_capacity(4);
        let first = icons.0.borrow_mut().insert_with_hash(0xdead_beef, vec![1]);
        let second = icons.0.borrow_mut().insert_with_hash(0xdead_beef, vec![2]);
        assert_ne!(first, second);
        assert_eq!(
            icons.0.borrow_mut().insert_with_hash(0xdead_beef, vec![1]),
            first
        );
        assert_eq!(
            icons.0.borrow_mut().insert_with_hash(0xdead_beef, vec![2]),
            second
        );
        assert!(
            matches!(icons.serve(&first), SchemeResponse::Data { body, .. } if body == vec![1])
        );
        assert!(
            matches!(icons.serve(&second), SchemeResponse::Data { body, .. } if body == vec![2])
        );
    }
}
