# Main process hardening, bug fixes and boundary cleanup

A record of a completed plan. Hardened `src/main/` file by file across `97ce4187`..`1dc0c937` (preserving `3cabd489`), followed by a second-model structure review (`48e55448`) and mechanical boundary rules (`1dc0c937`).

- **Settled.**
  1. Multi-window split pins: every shape mutation in `features/pins/open.rs` (`set_split`, `split_to_tab`, `tab_to_split`) reconciles all `roles::claims_of(state, pin)` across every Browser against `Kept`.
  2. Window close on Windows: `should_quit_on_close` keeps counting all windows so an open Mini Wren stays usable; `close_gone_profile` never quits the app on remove and opens a recent window if none remain.
  3. IPC wire: `PROFILE_SPACE = 0` stayed unchanged; `Toast.id` and `PermissionPrompt.id` moved from `u64` (`number`) to `String` with `src/renderer/ipc/client.ts` regenerated.
  4. Single SQLite connection and thin layers: `features/analytics/` writes through `State.db` (no `UsageStore` connection); profile and onboarding policy moved out of `db/` into `features/profiles/` and `features/onboarding.rs`; `menus/` builds pure descriptors while `features/commands/` owns menu and popup orchestration; `ipc/` handlers translate to single feature actions.
  5. Mechanical rules (`1dc0c937`): `scripts/check/boundary-rules.ts` now enforces `db/` isolation from `wren` and `app::strings`, `rusqlite` isolation to `db/` and `features/import/`, `impl State` only in `app/mod.rs`, no `analytics::record` in `ipc/` (except `ipc/analytics.rs`) or `menus/`, pin-shape DB writes only in `pins/open.rs`, and profile create/sync only in `features/profiles/`.
  6. Proposed Wren Runtime APIs: report auto-PiP refusal directly from `BrowserTab::request_auto_pip` (replacing the 3 s timeout in `tabs/auto_pip.rs`) and expose `has_action: bool` on `WrenExtensionInfo` (replacing the 5-retry cap in `import/land/extensions.rs`).
- **Verified.**
  - This Mac (`1dc0c937`): `bun run format`, `bun run check`, `bun run test:ts` (252 passed) and `bun run test:cargo` (342 passed) all exited `0`. Live `bun run test:e2e`: `sidebar-drags` (207 checks) and the remaining 6 scenarios (`peeks`, `spaces`, `omnibox-find`, `downloads`, `window`, `layouts`, 29 checks) all passed (`236` live checks total; note: running another scenario directly after `sidebar-drags` in one launch hits a pre-existing `origin/main` `449282be` stall in `resetWindow` where Chromium leaves `/still/0` at `shows_loading = true, load_progress = 0` without sending the HTTP request).
  - The Windows laptop (`1dc0c937`): `bun run check` and `bun run test:cargo` (371 passed) both exited `0`.
  - Second-model structure review (Claude Opus 5.6 High): all 17 findings resolved in `48e55448`.
- **Deferred.** Replacing `Db::open`'s in-memory fallback with a startup error UI (revisit as a product decision; `Db::fell_back()` safely skips destructive and first-run actions meanwhile).
