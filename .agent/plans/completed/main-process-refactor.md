# Main process refactor, structure cleanup and invariants

A record of a completed plan. Cleaned up `src/main/` structure, state ownership, command dispatch, write paths and documentation across `fa7748f3`..`7ea38327`, plus follow-up `53b6a68e` unifying tab pre-close requests.

- **Settled.**
  1. `src/main/` root holds only `app/`, `features/` (all 22 browser features), `testing/` (dev perf/e2e/shots runner) and the five layers (`db/`, `ipc/`, `menus/`, `pages/`, `platform/`).
  2. Each stateful feature owns one `State` field (`Windows` with `devtools` first for drop order, `SettingsState`, `Onboarding`). Per-window state stays on `BrowserWindow` as one opaque RAII struct per owning module (`Told`, `WindowOmnibox`, `WindowInputLocks`, `WindowTopColours`, `PageCounts`), with zero rule exceptions.
  3. Typed `features/commands/` (`FixedCommand::id`, `AppCommand`, `Front`) owns menu/shortcut IDs and dispatch, removing the `menus -> app::commands` exception from `scripts/check/boundary-rules.ts` (`10f1a11b`).
  4. Single write/lifecycle paths: `windows/close.rs::remove` for browser window removal, `settings::update` for persisted settings, `quit_warning::set_enabled` for Warn Before Quitting, `tabs/list.rs::at_list` for listed-tab indices, and `tabs/closes.rs::try_close` / `try_close_then` for tab close requests (with `tabs/mod.rs::changed` as the single post-close path).
  5. Cross-window `PageWindow` queries use stateless `PageKind` helpers (`app::for_each_page_window`, `app::with_ui_devtools_page`), leaving `close_other_key_window` browser-windows-only so ⌘W still closes Settings.
  6. All `src/main/**/README.md` files use plain English with `Owns` / `Does not own` / `Invariants`, backed by an Invariants index in `src/main/README.md`. `src/renderer/ipc/client.ts` stayed unchanged.
- **Verified.** `bun run format`, `bun run check`, `bun run test:ts` (238 tests) and `bun run test:cargo` (256 tests) all exited `0` on this Mac, plus link/path checks across all touched READMEs.
- **Deferred.** Windows laptop verification (unreachable via Rex during close-out), live UI check and `bun run test:e2e`, second-model structure review, `Db::open` in-memory fallback (documented as a caveat in `src/main/db/README.md`), and further primitive funneling (`sidebar/items/menu.rs` raw tab/split/group calls, `ipc/browser.rs` direct `activate`/`set_muted`, and mechanical enforcement of single-owner invariants).
