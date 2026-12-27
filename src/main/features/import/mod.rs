// Bringing the user's things over from the browser they used before, on
// wren://migrate and in onboarding (ipc/migrate.rs). Each source is a
// browser built on an engine (source.rs, sources.rs); the pages list what
// it has (listing.rs), read on a thread of its own, and it is landed in
// Wren on the main thread, one run at a time (run/, land/).

mod browsers;
mod crypto;
mod data;
mod engines;
mod favicons;
mod land;
pub mod listing;
pub mod run;
mod snapshot;
mod source;
mod sources;

use std::any::Any;
use std::cell::RefCell;
use std::panic::{AssertUnwindSafe, catch_unwind};

use wren::MainThread;

use crate::app::main_thread::MainHandle;
use crate::platform;
pub use data::SpaceCount;
pub use land::extensions::retry as pin_waiting_extensions;
pub use land::profiles::Landing;
pub use source::{ReadError, Source, SourceProfile, SpaceSurvey, Survey};
use sources::SOURCES;

/// What `import/` keeps between calls: the active or last migration run
/// (run/) and the extension pins waiting for Chromium to expose their
/// actions (land/extensions.rs).
pub struct Import {
    pub(crate) run: run::RunStore,
    pub(crate) extension_pins: land::extensions::Waiting,
}

impl Default for Import {
    fn default() -> Self {
        snapshot::sweep_stale_temp_dirs();
        Self {
            run: run::RunStore::default(),
            extension_pins: land::extensions::Waiting::default(),
        }
    }
}

/// Runs `work` on a worker thread, catching panics so a broken reader cannot
/// wedge future imports or leave IPC callers waiting forever, then delivers
/// the outcome to `then` on the main thread.
fn spawn_worker<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
    then: impl FnOnce(MainThread, Result<T, String>) + 'static,
) {
    let then = MainHandle::new(RefCell::new(Some(then)));
    let worker_then = then.clone();
    let spawned = std::thread::Builder::new()
        .name("wren-import".into())
        .spawn(move || {
            let outcome = run_catching_panic(work);
            let _ = wren::post_to_main_thread(move |mt| {
                if let Some(then) = worker_then.get().and_then(|slot| slot.borrow_mut().take()) {
                    then(mt, outcome);
                }
            });
        });
    if let Err(error) = spawned {
        let message = error.to_string();
        eprintln!("Wren could not start an import worker thread: {message}");
        let _ = wren::post_to_main_thread(move |mt| {
            if let Some(then) = then.get().and_then(|slot| slot.borrow_mut().take()) {
                then(mt, Err(message));
            }
        });
    }
}

fn run_catching_panic<T>(work: impl FnOnce() -> T) -> Result<T, String> {
    catch_unwind(AssertUnwindSafe(work)).map_err(panic_message)
}

fn panic_message(payload: Box<dyn Any + Send>) -> String {
    if let Some(message) = payload.downcast_ref::<&str>() {
        (*message).to_owned()
    } else if let Some(message) = payload.downcast_ref::<String>() {
        message.clone()
    } else {
        "worker thread panicked".to_owned()
    }
}

/// The source with `id`, if it is installed.
pub fn source(id: &str) -> Option<&'static dyn Source> {
    SOURCES
        .iter()
        .copied()
        .find(|source| source.about().id == id && platform::is_app_installed(source.about().app))
}

/// Every source installed, by name, with its app's icon at `size` points
/// and `scale` pixels per point.
pub fn installed_sources(size: f64, scale: f64) -> Vec<(&'static dyn Source, Vec<u8>)> {
    SOURCES
        .iter()
        .filter_map(|source| {
            Some((
                *source,
                platform::installed_app_icon(source.about().app, size, scale)?,
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catches_worker_panics_with_their_messages() {
        assert_eq!(run_catching_panic(|| 42), Ok(42));
        assert_eq!(
            run_catching_panic::<()>(|| panic!("corrupt store")),
            Err("corrupt store".to_owned())
        );
        assert_eq!(
            run_catching_panic::<()>(|| panic!("bad row {}", 7)),
            Err("bad row 7".to_owned())
        );
        assert_eq!(
            run_catching_panic::<()>(|| std::panic::panic_any(123usize)),
            Err("worker thread panicked".to_owned())
        );
    }
}
