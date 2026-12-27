# `app/`

Core runtime wiring for the main process. See [src/main/README.md](../README.md) for overall architecture.

## Owns

- `State`, startup (`State::start`) and stateless `PageKind` queries across open `PageWindow`s (`mod.rs`).
- Wren Runtime's `App` trait callbacks (`callbacks.rs`), routing events to features.
- Release channel metadata (`channel.rs`), main-thread transfer wrappers (`main_thread.rs`) and generated UI strings (`strings.rs`, built by `scripts/generate/strings.ts`).

## Does not own

- Feature rules or conditional branching on app state. Move those into the owning module under `features/`.
- Main-menu and shortcut command dispatch, in `features/commands/`.

## Invariants

- **Invalidate cached tab state first.** `callbacks.rs::changed` must call `ipc::forget_changed` on every window before any feature or IPC sender notifies a page (enforced by review).
- **Only `app/mod.rs` defines methods on `State`.** Feature actions are free functions `feature::action(state, ...)` so call sites name the owning module (enforced by review).
- **Do not include Settings in `close_other_key_window`.** Derived `PageKind` helpers serve UI DevTools, Reload UI and `quit_committed`; `close_other_key_window` receives browser windows only so ⌘W closes Settings (enforced by review).

## Rules

- Keep `callbacks.rs` thin: find the target window or `Browser` and call the owning feature.
- Never pass `!Send` values across `wren::post_to_main_thread` via `thread_local!`; wrap them with `MainOnce` or `MainHandle` (`main_thread.rs`).
