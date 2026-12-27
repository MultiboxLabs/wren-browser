# `testing/`

Support for page-driven automated runs started by `bun run test:perf`, `bun run test:e2e` and `bun run shots`. [The main process](../README.md) explains how top-level modules fit together.

## Owns

- Reading `WREN_PERF` configuration, isolated run data folders, Chromium launch switches and JSONL output (`mod.rs`).
- Per-window IPC byte and batch counters (`counts.rs`, held on `BrowserWindow`).
- Native menu text serialization and label lookup for e2e assertions (`menu.rs`).

## Does not own

- The `perf.*` IPC contract and handlers, in `ipc/perf.rs`.
- Browser behaviour under test, in `features/`.

## Invariants

- **Dev builds only.** `Perf::from_env` (`testing/mod.rs`) returns `None` outside `Channel::Dev` so Stable and Beta builds never activate automated run hooks or expose `perf.*` actions.
- **No analytics during runs.** `features/analytics/mod.rs` disables sending whenever `State.perf` is `Some`.
