# `features/analytics/`

Usage analytics and crash reporting. See [src/main/README.md](../../README.md) for feature rules.

## Owns

- Typed event definitions (`event.rs::Event`), counting and PostHog delivery (`mod.rs::Analytics`, `sender.rs`).
- The usage report, one for each day of use of a run (`report.rs`), with how Wren is set up (`setup.rs`).
- UI page crash watching, Rust panic capture and path sanitisation (`crashes.rs`), and finding new Crashpad minidumps (`crashpad.rs`).

## Does not own

- Deciding when user actions are recorded. Each feature's user-triggered action calls `analytics::record(state, ...)` once.
- Persisting the usage report and unsent events on disk, in `db/analytics.rs`.

## Invariants

- **Privacy by type.** Only fields declared on `event.rs::Event` leave the app; never record URLs, page titles, typed text or user/profile names (enforced by type system and review).
- **Single database connection and lazy sender.** Usage counts persist through `State.db` (`db/analytics.rs`), not a second SQLite connection, and `sender.rs`'s background thread starts lazily only when sharing is on and there is an event to send, and blocks with no polling timer while its queue is empty (enforced by `mod.rs` and `sender.rs`).
- **An event stays saved until PostHog answers.** `mod.rs::Sending::send` saves it before the sender has it, and `settle` lets it go once it is accepted or refused for good, so a crash or being offline loses none (enforced by unit tests and review).
- **A report is saved from launch until a clean quit.** One found at launch means the last run did not quit, and is sent with an `unclean_exit`, so nothing may save one once `quit` has closed it (enforced by `Sending::report` being `None` and review).
- **Only the owner of the database counts or sends.** A second launch opens the first's file before Wren Runtime ends it, so `Analytics::start` checks `Db::is_ours` (enforced by review).
- **Dev and test builds never send.** `mod.rs::sends` disables PostHog delivery for `Channel::Dev` and whenever `State.perf` is `Some` (enforced by unit tests).
