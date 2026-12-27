// Worker runners and main-thread landing adapters for each step of a
// migration run (run/mod.rs): batched readers with bounded backpressure for
// history and cookies, whole-tree readers for bookmarks and spaces, and
// Chrome Web Store extension installation.

use std::collections::HashMap;
use std::rc::{Rc, Weak};
use std::sync::{Arc, Condvar, Mutex};

use wren::{CookieResult, MainThread, Profile, WebStoreInstallResult};

use super::{Step, landed_batch, read_failed, read_over, with};
use crate::app::main_thread::MainHandle;
use crate::app::{State, strings};
use crate::features::import::data::{Bookmarks, Spaces};
use crate::features::import::land::{bookmarks, extensions, spaces};
use crate::features::import::source::{ReadError, SpaceSurvey};
use crate::features::import::spawn_worker;

/// Maximum batches allowed in flight between a reader thread and Chromium's
/// async writer so large history or cookie tables cannot pile up unbounded
/// vectors on the main-thread queue.
const MAX_IN_FLIGHT_BATCHES: usize = 4;

/// Takes Wren's word on a batch: how much of it landed, or why none did.
pub(super) type BatchLanded = Box<dyn FnOnce(Result<Landed, String>)>;

/// How much of a batch landed, and how much Wren refused or skipped.
pub(super) struct Landed {
    pub(super) count: usize,
    pub(super) refused: usize,
}

impl Landed {
    /// `count` landed, and nothing was refused that the user should hear of.
    pub(super) fn all(count: usize) -> Landed {
        Landed { count, refused: 0 }
    }
}

// Counting semaphore bounding in-flight batches; only the worker blocks on
// `acquire`, while the main thread releases permits on drop.
struct BatchGate {
    in_flight: Mutex<usize>,
    ready: Condvar,
    limit: usize,
}

struct BatchPermit {
    gate: Arc<BatchGate>,
}

impl BatchGate {
    fn new(limit: usize) -> Arc<Self> {
        Arc::new(Self {
            in_flight: Mutex::new(0),
            ready: Condvar::new(),
            limit: limit.max(1),
        })
    }

    fn acquire(self: &Arc<Self>) -> BatchPermit {
        let mut in_flight = self.in_flight.lock().unwrap_or_else(|e| e.into_inner());
        while *in_flight >= self.limit {
            in_flight = self
                .ready
                .wait(in_flight)
                .unwrap_or_else(|e| e.into_inner());
        }
        *in_flight += 1;
        BatchPermit {
            gate: Arc::clone(self),
        }
    }
}

impl Drop for BatchPermit {
    fn drop(&mut self) {
        let mut in_flight = self
            .gate
            .in_flight
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        *in_flight = in_flight.saturating_sub(1);
        self.gate.ready.notify_one();
    }
}

// Installs the extensions chosen that the step's route has, from the Chrome
// Web Store, into its Wren profile, and pins those the source pinned.
pub(super) fn install_extensions(app: &Rc<State>, mt: MainThread, step: Step, to: &Profile) {
    let chosen: Vec<(String, Option<usize>)> = with(app, step.run, |run| {
        run.routes[step.route]
            .survey
            .extensions
            .iter()
            .filter(|extension| run.extensions.contains(&extension.id))
            .map(|extension| (extension.id.clone(), extension.pinned))
            .collect()
    })
    .unwrap_or_default();
    if chosen.is_empty() {
        return read_over(app, mt, step, None);
    }
    with(app, step.run, |run| run.progress.add_pending());
    let ids: Vec<String> = chosen.iter().map(|(id, _)| id.clone()).collect();
    let names: Vec<&str> = ids.iter().map(String::as_str).collect();
    let profile = to.clone();
    let weak = Rc::downgrade(app);
    to.install_from_web_store(&names, move |result| {
        let Some(app) = weak.upgrade() else { return };
        let installed = result
            .map(|results| {
                let installed: Vec<bool> = results
                    .iter()
                    .map(|each| {
                        matches!(
                            each,
                            WebStoreInstallResult::Installed
                                | WebStoreInstallResult::AlreadyInstalled
                        )
                    })
                    .collect();
                let pins = chosen
                    .into_iter()
                    .zip(&installed)
                    .filter_map(|(pin, installed)| installed.then_some(pin))
                    .collect();
                extensions::pin(&app, &profile, pins);
                let missing = installed.iter().filter(|each| !**each).count();
                Landed {
                    count: results.len() - missing,
                    refused: missing,
                }
            })
            .map_err(|error| error.to_string());
        landed_batch(&app, mt, step, installed);
    });
    read_over(app, mt, step, None);
}

// What Wren wrote of a batch of cookies, and what it refused. Why each was
// refused goes to the log, as the page says only how many.
pub(super) fn cookies_landed(results: &[CookieResult]) -> Landed {
    let mut refused: HashMap<String, usize> = HashMap::new();
    for result in results {
        if *result != CookieResult::Written {
            *refused.entry(format!("{result:?}")).or_default() += 1;
        }
    }
    if !refused.is_empty() {
        eprintln!("Wren refused cookies brought over: {refused:?}");
    }
    let count = results.len() - refused.values().sum::<usize>();
    Landed {
        count,
        refused: results.len() - count,
    }
}

// Reads a step's thing on a thread, a batch at a time, and hands each batch
// to Wren (`land`) on the main thread, in the route's Wren profile. `read`
// answers how much it could not read.
pub(super) fn in_batches<T: Send + 'static>(
    app: &Rc<State>,
    step: Step,
    source: &'static str,
    read: impl FnOnce(&mut dyn FnMut(Vec<T>)) -> Result<usize, ReadError> + Send + 'static,
    land: fn(&Profile, &[T], BatchLanded),
) {
    let handle = MainHandle::new(Rc::downgrade(app));
    let weak = Rc::downgrade(app);
    let gate = BatchGate::new(MAX_IN_FLIGHT_BATCHES);
    spawn_worker(
        move || {
            read(&mut |batch| {
                let permit = gate.acquire();
                let batch_handle = handle.clone();
                let _ = wren::post_to_main_thread(move |mt| {
                    let Some(app) = batch_handle.get().and_then(Weak::upgrade) else {
                        return;
                    };
                    let Some(to) = with(&app, step.run, |run| {
                        run.progress.add_pending();
                        run.routes[step.route].to.clone()
                    }) else {
                        return;
                    };
                    let weak = Rc::downgrade(&app);
                    land(
                        &to,
                        &batch,
                        Box::new(move |result| {
                            drop(permit);
                            if let Some(app) = weak.upgrade() {
                                landed_batch(&app, mt, step, result);
                            }
                        }),
                    );
                });
            })
        },
        move |mt, outcome| {
            let Some(app) = weak.upgrade() else { return };
            match outcome {
                Ok(Ok(unread)) => {
                    with(&app, step.run, |run| {
                        run.progress.record_skipped(step.thing, unread);
                    });
                    read_over(&app, mt, step, None);
                }
                Ok(Err(error)) => read_failed(&app, mt, step, source, error),
                Err(panic) => {
                    eprintln!("Wren panicked reading {source}: {panic}");
                    read_failed(&app, mt, step, source, ReadError::Unreadable(panic));
                }
            }
        },
    );
}

// Reads a step's thing whole on a thread, then lands it (`land`) on the
// main thread, in the route's Wren profile.
pub(super) fn whole<T: Send + 'static>(
    app: &Rc<State>,
    step: Step,
    source: &'static str,
    read: impl FnOnce() -> Result<T, ReadError> + Send + 'static,
    land: fn(&Rc<State>, MainThread, Step, T) -> Option<String>,
) {
    let weak = Rc::downgrade(app);
    spawn_worker(read, move |mt, outcome| {
        let Some(app) = weak.upgrade() else { return };
        match outcome {
            Ok(Ok(read)) => {
                let why = land(&app, mt, step, read);
                read_over(&app, mt, step, why);
            }
            Ok(Err(error)) => read_failed(&app, mt, step, source, error),
            Err(panic) => {
                eprintln!("Wren panicked reading {source}: {panic}");
                read_failed(&app, mt, step, source, ReadError::Unreadable(panic));
            }
        }
    });
}

// Lands a route's bookmarks as pins in its Wren profile: why they did not,
// if not.
pub(super) fn land_bookmarks(
    app: &Rc<State>,
    mt: MainThread,
    step: Step,
    read: Bookmarks,
) -> Option<String> {
    let (to, bar_in_folder) = with(app, step.run, |run| {
        (
            run.routes[step.route].to.id(),
            run.source.bookmarks_bar_in_folder(),
        )
    })?;
    let Some(entry) = mt.profile_list().into_iter().find(|entry| entry.id == to) else {
        return Some(strings::import::errors::LANDING_GONE.into());
    };
    let count = read.count();
    let added = match bookmarks::land(app, &entry, read, bar_in_folder) {
        Ok(added) => added,
        Err(error) => return Some(error),
    };
    let skipped = count.saturating_sub(added);
    with(app, step.run, |run| {
        run.progress.record_landed(step.thing, added);
        run.progress.record_skipped(step.thing, skipped);
    });
    None
}

// Lands a route's spaces in its Wren profile: why they did not, if not.
pub(super) fn land_spaces(
    app: &Rc<State>,
    mt: MainThread,
    step: Step,
    read: Spaces,
) -> Option<String> {
    let count = read.count();
    let (to, made) = with(app, step.run, |run| {
        // Spaces a survey could not count are counted now, as they are read.
        if run.routes[step.route].survey.spaces == Some(SpaceSurvey::Locked) {
            run.progress.add_total(step.thing, count.pins);
        }
        let route = &run.routes[step.route];
        (route.to.id(), route.made)
    })?;
    if !mt.profile_list().iter().any(|entry| entry.id == to) {
        return Some(strings::import::errors::LANDING_GONE.into());
    }
    let added = match spaces::land(app, &to, read, made) {
        Ok(added) => added,
        Err(error) => return Some(error),
    };
    with(app, step.run, |run| {
        run.progress.record_landed(step.thing, added.pins);
        run.progress
            .record_skipped(step.thing, added.skipped_spaces);
    });
    None
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::time::Duration;

    use super::*;

    // What Wren refuses is counted apart from what it writes.
    #[test]
    fn counts_the_cookies_refused() {
        let results = [
            CookieResult::Written,
            CookieResult::Invalid,
            CookieResult::Written,
            CookieResult::Expired,
        ];
        let landed = cookies_landed(&results);
        assert_eq!((landed.count, landed.refused), (2, 2));
    }

    #[test]
    fn batch_gate_blocks_past_limit_until_permit_drops() {
        let gate = BatchGate::new(2);
        let first = gate.acquire();
        let second = gate.acquire();

        let worker_gate = Arc::clone(&gate);
        let (entered_tx, entered_rx) = mpsc::channel();
        let (acquired_tx, acquired_rx) = mpsc::channel();
        let handle = std::thread::spawn(move || {
            entered_tx.send(()).unwrap();
            let _third = worker_gate.acquire();
            acquired_tx.send(()).unwrap();
        });

        entered_rx.recv().unwrap();
        assert!(acquired_rx.recv_timeout(Duration::from_millis(30)).is_err());

        drop(first);
        assert!(acquired_rx.recv_timeout(Duration::from_secs(2)).is_ok());
        drop(second);
        handle.join().unwrap();
    }
}
