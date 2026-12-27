# Main process hardening, bug fixes and boundary cleanup

A record of a completed plan. Hardened `src/main/` file by file across `97ce4187`..`7ca570f7` (preserving `3cabd489`).

- **Settled.**
  1. Multi-window split pins: every shape mutation in `features/pins/open.rs` (`set_split`, `split_to_tab`, `tab_to_split`) reconciles all `roles::claims_of(state, pin)` across every Browser against `Kept`.
  2. Window close on Windows: `should_quit_on_close` keeps counting all windows so an open Mini Wren stays usable; `close_gone_profile` never quits the app on remove and opens a recent window if none remain.
  3. IPC wire: `PROFILE_SPACE = 0` stayed unchanged; `Toast.id` and `PermissionPrompt.id` moved from `u64` (`number`) to `String` with `src/renderer/ipc/client.ts` regenerated.
  4. Single SQLite connection and thin layers: `features/analytics/` writes through `State.db` (no `UsageStore` connection); profile and onboarding policy moved out of `db/` into `features/profiles/` and `features/onboarding.rs`; `menus/` builds pure descriptors while `features/commands/` owns menu orchestration; `ipc/` handlers translate to single feature actions.
  5. New splits and invariants documented in `src/main/README.md`, `db/README.md`, `pages/README.md` and touched feature READMEs (`db/pins/`, `import/run/`, `downloads/item.rs`, `analytics/crashes.rs`).
- **Verified.** On this Mac: `bun run format`, `bun run check`, `bun run test:ts` and `bun run test:cargo` (339 passed, 0 failed) all exited `0`. On the Windows laptop: `bun run check` and `bun run test:cargo` (368 passed, 0 failed) both exited `0`. Three independent final-audit subagents verified `c5c961f7..2af1b26f` against the code and READMEs, and every finding was fixed in `7ca570f7`.
- **Deferred.** Live UI verification and `bun run test:e2e`, second-model structure review, replacing `Db::open`'s in-memory fallback with a startup error UI, and any new mechanical rules in `scripts/check/boundary-rules.ts` (to go in their own commit if wanted).
