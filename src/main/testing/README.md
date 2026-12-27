# `testing/`

Support for page-driven automated runs started by `bun run test:perf`, `bun run test:e2e` and `bun run shots` (`scripts/run/page-run.ts`). See [src/main/README.md](../README.md) for top-level layout.

## Owns

- Loading `WREN_PERF` configuration, isolated run data folders, Chromium launch switches and JSONL output (`mod.rs::Perf`).
- Per-window IPC byte and batch counters (`counts.rs::PageCounts`, held on `BrowserWindow`).
- Native menu text formatting and label lookup for e2e assertions (`menu.rs`).

## Does not own

- The `perf.*` IPC contract and handlers, in `ipc/perf.rs`.
- Browser behaviour under test, in `features/`.

## Invariants

- **Dev builds only.** `Perf::from_env` (`testing/mod.rs`) returns `None` outside `Channel::Dev`, so Stable and Beta binaries never activate test hooks or answer `perf.*` actions (enforced by `Perf::from_env` + `ipc/perf.rs::in_run`).
- **No analytics during runs.** `features/analytics/mod.rs` disables sending whenever `State.perf` is `Some` (enforced by unit tests).
