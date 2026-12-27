// Per-window IPC message counters recorded during a performance run, held by
// `BrowserWindow` and drained by `perf.counts`.

use std::cell::RefCell;

use serde::Serialize;
use ts_rs::TS;

/// What a window's page has been sent of its tabs during a run, which the
/// page reads and clears (`perf.counts`).
#[derive(Default)]
pub struct PageCounts(RefCell<Counts>);

/// What a page has been sent of its tabs since it last asked.
#[derive(Default, Serialize, TS)]
#[ts(rename = "PerfCounts")]
pub struct Counts {
    /// The length of each message of tabs, in bytes of JSON.
    bytes: Vec<usize>,
    /// How many batches of Chromium's changes sent the page any.
    batches: u32,
}

impl PageCounts {
    /// Records one tab message sent to the page, in JSON bytes.
    pub fn sent(&self, bytes: usize) {
        self.0.borrow_mut().bytes.push(bytes);
    }

    /// Number of tab messages sent since the last `take`.
    pub fn messages(&self) -> usize {
        self.0.borrow().bytes.len()
    }

    /// Marks the end of a Chromium change batch, counting it if any tab
    /// messages were sent since `before`.
    pub fn batch_done(&self, before: usize) {
        let mut counts = self.0.borrow_mut();
        if counts.bytes.len() > before {
            counts.batches += 1;
        }
    }

    /// Returns the accumulated counts and resets them to empty.
    pub fn take(&self) -> Counts {
        self.0.take()
    }
}
