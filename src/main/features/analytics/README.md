# `features/analytics/`

Usage analytics and crash reporting. See [src/main/README.md](../../README.md) for feature rules.

## Owns

- Typed event definitions (`event.rs::Event`), counting and lazy PostHog delivery (`mod.rs::Analytics`, `sender.rs`).
- UI page crash watching, Rust panic capture and path sanitisation (`crashes.rs`), and Crashpad minidump counting (`crashpad.rs`).

## Does not own

- Deciding when user actions are recorded. Each feature's user-triggered action calls `analytics::record(state, ...)` once.
- Persisting counts on disk between launches, in `db/analytics.rs`.

## Invariants

- **Privacy by type.** Only fields declared on `event.rs::Event` leave the app; never record URLs, page titles, typed text or user/profile names (enforced by type system and review).
- **Single database connection and lazy sender.** Usage counts persist through `State.db` (`db/analytics.rs`), not a second SQLite connection, and `sender.rs`'s background thread starts lazily only when sharing is on and blocks with no polling timer while its queue is empty (enforced by `mod.rs` and `sender.rs`).
- **Dev and test builds never send.** `mod.rs::sends` disables PostHog delivery for `Channel::Dev` and whenever `State.perf` is `Some` (enforced by unit tests).
