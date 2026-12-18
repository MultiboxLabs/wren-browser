// Carrying main-thread-only (`!Send`) values across a background thread so
// they come back to the main thread through `wren::post_to_main_thread`.
//
// `wren::post_to_main_thread` requires a `Send + 'static` closure, so
// handles like `Rc<State>`, `SchemeRequest` or main-thread callbacks cannot
// be moved into it directly. `MainOnce` and `MainHandle` wrap a value with
// the `ThreadId` of the thread that created it and only ever expose or drop
// the inner value on that thread.

use std::mem::ManuallyDrop;
use std::sync::Arc;
use std::thread::{self, ThreadId};

/// A main-thread-only value that can cross to a background thread and back,
/// to be taken once on the thread that created it.
pub struct MainOnce<T> {
    thread: ThreadId,
    value: ManuallyDrop<Option<T>>,
}

// SAFETY: `value` is never read, mutated or dropped on any thread other than
// `self.thread`, checked via `thread::current().id()`. `MainOnce` is not
// `Sync`, so only one thread holds it at a time.
unsafe impl<T> Send for MainOnce<T> {}

impl<T> MainOnce<T> {
    /// Wraps `value`, bound to the current thread.
    pub fn new(value: T) -> Self {
        Self {
            thread: thread::current().id(),
            value: ManuallyDrop::new(Some(value)),
        }
    }

    /// Takes the value back on the thread that created it; `None` on any
    /// other thread.
    pub fn take(mut self) -> Option<T> {
        if thread::current().id() == self.thread {
            self.value.take()
        } else {
            None
        }
    }
}

impl<T> Drop for MainOnce<T> {
    fn drop(&mut self) {
        if thread::current().id() == self.thread {
            // SAFETY: `value` is dropped once, on the thread that created it.
            unsafe { ManuallyDrop::drop(&mut self.value) };
        }
        // Dropped off the owning thread (only possible if a worker panics or
        // `post_to_main_thread` fails during shutdown): leave `value`
        // untouched rather than dropping a `!Send` value on the wrong thread.
    }
}

/// A clonable handle to a main-thread-only value (such as `Weak<State>`)
/// that background threads may carry and pass back to the main thread.
pub struct MainHandle<T> {
    inner: Arc<MainSlot<T>>,
}

struct MainSlot<T> {
    thread: ThreadId,
    value: ManuallyDrop<T>,
}

// SAFETY: `value` is only exposed by shared reference (`&T`) or dropped on
// `self.thread`, checked via `thread::current().id()`. A single thread cannot
// race with itself, and `Drop` runs only after the last `Arc` clone is gone.
unsafe impl<T> Send for MainSlot<T> {}
unsafe impl<T> Sync for MainSlot<T> {}

impl<T> Clone for MainHandle<T> {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

impl<T> MainHandle<T> {
    /// Wraps `value`, bound to the current thread.
    pub fn new(value: T) -> Self {
        Self {
            inner: Arc::new(MainSlot {
                thread: thread::current().id(),
                value: ManuallyDrop::new(value),
            }),
        }
    }

    /// Borrows the value on the thread that created it; `None` on any other
    /// thread.
    pub fn get(&self) -> Option<&T> {
        (thread::current().id() == self.inner.thread).then(|| &*self.inner.value)
    }
}

impl<T> Drop for MainSlot<T> {
    fn drop(&mut self) {
        if thread::current().id() == self.thread {
            // SAFETY: `value` is dropped once, on the thread that created it.
            unsafe { ManuallyDrop::drop(&mut self.value) };
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use super::*;

    #[test]
    fn main_once_round_trips_through_another_thread() {
        let value = Rc::new(Cell::new(1));
        let wrapped = MainOnce::new(value.clone());
        let returned = thread::spawn(move || wrapped).join().unwrap();
        let taken = returned.take().expect("on owning thread");
        taken.set(2);
        assert_eq!(value.get(), 2);
    }

    #[test]
    fn main_once_refuses_take_off_owning_thread() {
        let value = Rc::new(Cell::new(7));
        let wrapped = MainOnce::new(value);
        let taken = thread::spawn(move || wrapped.take().is_some())
            .join()
            .unwrap();
        assert!(!taken);
    }

    #[test]
    fn main_handle_exposes_only_on_owning_thread() {
        let value = Rc::new(Cell::new(10));
        let handle = MainHandle::new(Rc::downgrade(&value));
        let worker = handle.clone();
        let seen_off_thread = thread::spawn(move || worker.get().is_some())
            .join()
            .unwrap();
        assert!(!seen_off_thread);
        let upgraded = handle.get().and_then(|weak| weak.upgrade()).unwrap();
        assert_eq!(upgraded.get(), 10);
    }
}
