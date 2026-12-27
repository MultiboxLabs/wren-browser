# `features/analytics/`

Usage analytics and crash reporting. See [src/main/README.md](../../README.md) for feature rules.

## Owns

- Typed event definitions (`event.rs::Event`), batched counting and PostHog delivery (`mod.rs::Analytics`, `sender.rs`).
- UI page crash watching (`mod.rs::watch_page_crashes`), Rust panic capture (`mod.rs::catch_panics`) and Crashpad minidump counting (`crashpad.rs`).

## Does not own

- Deciding when user actions are recorded. Each feature's user-triggered action calls `state.analytics.record(...)` once.
- Persisting counts on disk between launches, in `db/analytics.rs`.

## Invariants

- **Privacy by type.** Only fields declared on `event.rs::Event` leave the app; never record URLs, page titles, typed text or user/profile names (enforced by type system and review).
- **Non-blocking delivery.** Network sends run exclusively on `sender.rs`'s background thread so the main thread never blocks (enforced by `sender.rs`).
- **Dev and test builds never send.** `mod.rs::sends` disables PostHog delivery for `Channel::Dev` and whenever `State.perf` is `Some` (enforced by unit tests).
