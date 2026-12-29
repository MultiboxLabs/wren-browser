# `features/import/`

Importing spaces, bookmarks, history, cookies and extensions from other browsers (`wren://migrate` and onboarding). See [src/main/README.md](../../README.md) for feature rules.

## Owns

- Supported browser definitions (`sources.rs`, `browsers/`) and engine readers (`engines/{chromium,gecko,safari}/`).
- The hashes and ciphers for what a browser keeps encrypted on disk (`crypto.rs`), and choosing each pin's favicon from what an engine kept (`favicons.rs`).
- Discovering installed sources and listing available profile surveys (`listing.rs`).
- Running one migration at a time, landing data into Wren profiles (`run/`, `land/`), and sweeping stale temporary snapshot folders at startup (`mod.rs::start`).

## Does not own

- OS-level secret decryption and installed-app discovery, in `platform/{secrets,installed_apps}.rs`.
- `migrate.*` IPC handlers and progress events, in `ipc/migrate.rs`.

## Invariants

- **Read off the main thread, land on the main thread.** Source reading runs on a worker thread so UI stays responsive; landing posts batches back to the main thread (`run/`) because Wren Runtime and `Db` are main-thread only (enforced by `MainHandle` and `!Send` types).

## Rules

- Naming third-party browsers is allowed here because Wren imports their data. Nowhere else in the repository names a browser Wren takes design inspiration from (`AGENTS.md`).
