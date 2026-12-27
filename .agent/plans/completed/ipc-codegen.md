# One command for codegen, and an IPC contract that generates both sides

A record of a completed plan. Unified codegen under `bun run codegen`, moved browser behaviour out of `src/main/ipc/`, and generated `src/renderer/ipc/client.ts` from Rust `contract!` declarations across `40ea5205`..`26b8e459` (followed by relayed tab-page cleanup in `33b16f38`..`c5c961f7`).

- **Settled.**
  1. Rust `contract!` in `src/main/ipc/<name>.rs` is the single source of truth for calls, events and payload types (`ts-rs`), generating `src/renderer/ipc/client.ts` (kept in git and verified by `bun run codegen:ipc --check`).
  2. `bun run codegen` (`scripts/generate/`) runs `strings`, `cn` and `ipc`; `sync-bangs`, `sync-ublock` and `grain.ts` stay separate.
  3. `src/main/ipc/` only translates page calls, sends messages and keeps `told.rs`; Chromium's own UI (`omnibox.rs`, `tab_switcher.rs`, `quit_warning.rs`, `popovers/`, `page_info.rs`, `downloads/shelf.rs`) and `windows/changes.rs` live with their owning features.
  4. `scripts/check/boundary-rules.ts` enforces `contract!` completeness, `contract.rs` as the sole web-view/bridge registration and send path, no `ipc/` fields on `State`, and `src/renderer/ipc/` as the sole caller of `wren.invoke`/`wren.on`.
- **Verified.** On this Mac and on the Windows laptop (at `1dc0c937`): `bun run check` (including `bun run codegen:ipc --check`), `bun run test:ts` and `bun run test:cargo` all exited `0`, plus all 236 live `bun run test:e2e` checks on this Mac and an Opus 5.6 structure review (`48e55448`).
- **Deferred.** `bun run test:perf` comparison against `b509ab3b`, manual walkthrough of Settings/onboarding/import/omnibox/popovers, and deleting the superseded `neon/ipc-codegen` branch.
