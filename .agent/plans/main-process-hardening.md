# Main process hardening, bug fixes and boundary cleanup

## Progress and current state

- **Status:** in progress (approved)
- **Commits so far:** none (starts from `c5c961f7`)
- **Next step:** Execute Stage 1 (split-pin claim sync) while parallel worktrees execute 3A (`platform/` + `pages/`) and 3B (`import/`).

## Goal and non-goals

Fix the real bugs, panics, `RefCell` violations, lifecycle races, SQLite hazards, and remaining layer leaks in `src/main/` before refactoring `src/renderer/`.

- **In scope:** Bug fixes, invariant enforcement, single-owner funnels, and layer cleanup across `src/main/{app,db,features,ipc,menus,pages,platform,testing}/` plus their `README.md` files (and `Toast.id`/`PermissionPrompt.id` string IDs if approved).
- **Non-goals:** Broader `src/renderer/` refactoring, changing `PROFILE_SPACE = 0` (renderer state stores distinguish `0` from `null`), replacing `Db::open`'s in-memory fallback with a startup error UI, or editing `scripts/check/boundary-rules.ts` (any new mechanical rules go in a separate follow-up commit).

## Read first

- [src/main/README.md](../../src/main/README.md) and the `README.md` of every folder a stage touches (`db/`, `ipc/`, `menus/`, `pages/`, `platform/`, `testing/`, and each touched feature under `features/`).
- [.agent/workflow.md](../workflow.md) and [.agents/skills/writing/SKILL.md](../../.agents/skills/writing/SKILL.md).

## Decisions

1. **Multi-window split-pin behaviour (settled):** Every shape mutation in `pins/open.rs` (`open::split_to_tab` and new `open::tab_to_split`) keeps all `roles::claims_of(state, pin)` across every Browser in sync with `Kept`, matching `open::set_split` (split -> tab keeps the surviving side as side 0 and releases the other; tab -> split releases stale 1-tab claims in other Browsers to the list).
2. **Sole tabbed window with Mini Wren open (settled):** Leave `should_quit_on_close` counting all windows so the Mini Wren stays open for the user to finish using (clarify doc comment). Still fix `leave_gone_profiles` (own forget+remove path so deleting a profile never quits the app) and Dock click (open a tabbed window if none is open).
3. **IPC wire cleanups (settled):** Leave `PROFILE_SPACE = 0` untouched; convert `Toast.id` and `PermissionPrompt.id` from `u64` (`number`) to `String` (updating renderer callers and `bun run codegen:ipc`).

## Where it lands

- `src/main/db/pins/{mod,queries,place,tests}.rs` (splits 726-line `db/pins.rs`; `db/README.md`).
- `src/main/features/import/run/{mod,types,steps}.rs` (splits 834-line `import/run.rs`; `features/import/README.md`).
- `src/main/features/downloads/item.rs` (extracts DTOs from `downloads/mod.rs`; `features/downloads/README.md`).
- `src/main/features/analytics/crashes.rs` (extracts panic/page-crash helpers from `analytics/mod.rs`; `features/analytics/README.md`).
- `State.profiles` gains `listed: RefCell<HashSet<String>>` moved off `Db` (`features/profiles/README.md`).
- `State.commands` gains `ready: Cell<bool>` replacing the `ui_profile.is_none()` buffering heuristic (`features/commands/README.md`).
- `Db` gains `fell_back: bool` so in-memory fallback skips onboarding and `is_left_by_closed_window` (`db/README.md`).
- New append-only migration in `src/main/db/migrations.rs` adding `pins_by_parent` and `pins_by_space` indexes (`db/README.md`).
- No new layer-crossing edges; `ipc/tabs.rs` keeps `Tab` serialisation, `Told`, and `TabChanges` per `features/tabs/README.md` and `ipc/README.md`.

## Stages

Each stage ends in a working app and one commit. Parallel stages run in isolated git worktrees (`workspace: "branch"`), then the coordinator reviews every diff line-by-line, merges, runs full checks and commits each stage.

1. **Multi-window split-pin reconciliation and tests**
   - Reconcile all Browsers claiming a `PinId` on `tab_to_split` and `split_to_tab` (per Decision 1), guard `open_pin_of`/`whole` against length mismatch (`pins::update_url` panic), extract pure claim-remapping logic with unit tests, and fix `pins::open_in` to use the handed Browser/place.
2. **`open_browser` waiters, window close/gone-profile lifecycle, and page-gone cleanups**
   - Queue `FnOnce(Result<Browser, String>)` waiters in `Slot::Opening`, draining them _before_ `window.add` and failing them on every error/discard/forget/remove path (clearing `Slot::Opening` in the closing-window discard branch).
   - Defer `quit_warning::window_closing` and `items::forget_crossing` in `windows::close` until confirmed close (`remove`), adding `downloads::shelf::done`, `tab_switcher::closed`, and `menus::update_front_menu`; give `leave_gone_profiles` its own forget+remove path so deleting a profile never quits the app; clarify `should_quit_on_close` doc comment and check for no tabbed window on Dock click; fix `leave_gone_spaces` closing-window leak and `omnibox.browser_closed`; forget `key` if `open_page_window` fails; fix `open_for_profile` error handling and `new_incognito_window` `left_space()` fallback.
   - Gate `windows::open_held` on `!onboarding::is_open`; use `Commands.ready`; add `BrowserWindow::is_kept()` (stop writing SQLite session rows for incognito windows); deduplicate `default_place_for`, `profile_shown`, and `web_view_owner`; drain held queues on failure; drop `RefCell` borrows in `full_screen_finished` and `DevTools::tabs_changed`.
   - Fix page-reload/crash leaks: call `items::forget_crossing` and `omnibox::page_gone` in `windows/open.rs::watch_page_gone`, add `watch_page_gone` on Settings window to stop shortcut recording, fix Settings window closing flag + `Rc::ptr_eq`, fix `omnibox::open_bang` ordering + displaced query cleanup, answer replaced `QuitPrompt` in `quit_warning::ask`, close unrendered popovers in `popovers::once_open`.
3. **Parallel worktrees: (3A) `platform/` & `pages/` and (3B) `import/`**
   - **3A (`platform/` and `pages/`):** fix Windows `DevToolsState` `&'static` UB (use `Rc` + reuse `frame.rs` monitor helpers), Windows `set_full_screen` ordering, Windows context-menu fallback `KeyAction::Handled`, Windows maximised auto-hide taskbar gap, dead `active_paint`, macOS `secrets.rs` null-pointer guard, `platform/window.rs` `RefCell` callbacks + crash-reload backoff + multi-watcher parity, shared global-shortcut modifier validation (reject bare letters on macOS), shared `PageWindow::pointer`/`restore_saved_frame`/updater coalescing; `pages/`: LRU `Icons` + `contains()`, precomputed CSP `policy`, `Source::DevServer(Rc<DevServer>)`, strip `?` on asset routes, `TabImages::forget`, update comments and `pages/README.md`.
   - **3B (`import/`):** fix `import/run.rs` partial-batch `Stage::Failed` and multi-route `note()` sum; split into `run/{mod,types,steps}.rs` and drop `Run::app`; catch worker panics (`catch_unwind`) and bound batch backpressure; add cycle guards in `arc.rs`, `dia/sidebar.rs`, `zen.rs` (+ `HashMap` folder index), and `gecko/places.rs`; cap `mozlz4.rs` allocation + checked arithmetic; share `Pin::from_split_pages` (fixing Zen 1-tab splits); fix Windows UNC `file:////` URI in `snapshot.rs`, sweep stale `wren-import-*` folders at startup with owner-only permissions, fix stale comment; bound actionless extension pin retries; stop swallowing errors in `listing.rs`/`chromium/mod.rs`; use "landing gone" error for spaces; share worker-thread helper.
4. **Tab, peek, archive, drag-drop, and `pins::list` correctness and funnels**
   - Drop `RefCell` borrows before Wren Runtime calls in `peeks/{settle,hold}.rs` and `tabs/input.rs`.
   - Unify `tabs::shown` (fixing `closes::clear` for splits and peeks); make `tabs::archive` decide per row (tab + split partner + their peeks all due and not in use); guard `tabs::split_with_active` to `Role::Listed`; release both copies before `split_with` in `tabs::duplicate`; resolve peeks in `tabs::move_by`; count `TabOpened` in `groups::new_tab`.
   - Validate full destination in `sidebar/items/mod.rs::may_land` before `move_to_place`, preserving title/favicon on cross-profile tab-to-pin drops; remove `come_here` from `pins/list.rs::to_list`; expire stale `auto_pip` `Asked`/`SeenTooSoon`; in `tabs/rows.rs::move_to`, keep in-memory write first, persist SQLite after success, roll back on failure, and stop leaking OTR rows; fix `closes::try_close_then` `best_effort`; wire `tabs::browser_closed` (+ `TabImages::forget`) and `pins::browser_closed`; return `bool` from `tabs::changed` instead of calling `ipc::send_tabs` mid-batch.
   - Consolidate `tabs::{open,splits,groups,closes,find_in_browser}` and centralise pin DB mutations + `Kept` + single-broadcast batching in `pins/`; slim `sidebar/items/menu.rs` to thin dispatch.
5. **Parallel worktrees: (5A) `db/` integrity & cleanup and (5B) secondary features & `testing/`**
   - **5A (`db/`):** fix `db/rows.rs` count-based eviction; add migration with `pins_by_parent` and `pins_by_space` indexes; add `Db::fell_back` (skipping onboarding and `is_left_by_closed_window`); log-and-continue on schema downgrade and route `test_db()` through `prepare()`; split `db/pins/{mod,queries,place,tests}.rs` with `side` validation, `clamp_ratio`, `RawKind`, and `SELECT COUNT(*)`; deduplicate split favourites in `db/imports.rs` and add test keeping two same-named spaces in one batch; replace `profile_is_empty` with `SELECT NOT EXISTS`; guard `sync_profiles(&[])` and retry failed forgets; refactor `db/settings.rs` to one `SELECT key, value` map + `take()` + exhaustive `SettingsChange` destructuring + consistent errors; export `db::is_valid_space_icon`.
   - **5B (secondary features and `testing/`):** `updates.rs`: convert to `updates::action(state, ...)`, hold `Rc<Updater>`, fix startup race and sticky `asked`; `downloads/`: extract `downloads/item.rs`, bound thumbnail cache + check `icons.contains`, share extension helper, propagate `choose` errors; `settings/`: before/after `SettingChanged` diff, onboarding guard, `default_browser` funnel, stale macOS comment; `extensions/`: deduplicate `detach_port`, log DB error, `extensions::changed`; `page_info.rs`: log `site_action` errors, site snapshot helper; `quit_warning::changed`; `find_bar::{set_query,step}`; `testing/`: log/fail on malformed `WREN_PERF` without `"output"`, drop empty separator segments in `testing/menu.rs`.
6. **Profile/onboarding policy out of `db/` and safe onboarding profile deletion**
   - Move `Db.listed`, `sync_profiles`, `default_space`, `avatar`, and onboarding first-space policy out of `db/` into `features/profiles/` and `features/onboarding.rs`; prune `filling.loaded` on delete/sync; route `import/land/{profiles,spaces,bookmarks}.rs` through `features/{profiles,spaces}` and `db::is_valid_space_icon`.
   - Harden `onboarding::delete_startup_profile` so it never deletes a pre-existing profile with user data (skip on `Db::fell_back`, failed import, or non-empty/pre-existing startup profile); reject/rewrite `Landing::This` in `onboarding::import`.
7. **Commands, shortcuts, and main-menu orchestration**
   - Deduplicate `mini_wren/commands.rs` (fixing `ToggleFullScreen` in Mini Wren); unify `front::acts_on_front` + `is_allowed`, derive `Front.blocked` from the key window (false when Settings/DevTools is key), compute live `Front` in `commands::shortcut`, refresh front menu on space/browser/window changes, bring target window forward (or open one on macOS) on ⌘T/⌘L/Show Downloads/⌘1–9/Updates.
   - Move `Front`/shortcut orchestration out of `menus/main_menu/` into `commands/`, remove dummy-arg `enable_front` rebuilds; switch `shortcuts::Action::Item` to `FixedCommand`, add `F11` to `WINDOWS_RESERVED`, expose `also` keys in `rows::holder`, refresh New Mini Wren global key in `shortcuts::save` whenever it changes, stop registering browser shortcuts during onboarding; rename `download::REMOVE` to `"remove-download"` to fix Windows icon collision.
8. **`ipc/` and `menus/` thin-layer cleanup**
   - Strip remaining feature logic out of `ipc/{window,pins,downloads,omnibox,browser,find,site,default_browser,update,ad_block,migrate,profiles,perf}.rs` onto feature actions; in `ipc/tabs.rs`, skip send on `browser.tabs()` error and share `roles::expects_pinned`; add shared-slot `on_later_try` in `ipc/contract.rs`; fix `told.rs` O(N×M) scan, atomic unknown-ID check, and `icons.contains` favicon check; make `menus/item.rs` and `menus/main_menu/popup.rs` pure descriptor builders (and fix trailing debug separator); convert `Toast.id`/`PermissionPrompt.id` to `String` + `bun run codegen:ipc` if Decision 3 approved.
9. **`analytics/` single-connection refactor and final audit**
   - Convert `analytics` to `analytics::record(state, ...)` writing through `state.db` (private `&Db` helper for `Analytics::start`), removing `UsageStore`'s second SQLite connection; sleep on `messages.recv()` when empty and lazy-start `Sender` only when sharing is on; split `crashes.rs`; update `db/README.md` and `features/analytics/README.md`.
   - Run a fresh final verification audit across `src/main/` to confirm no regressions, leaks, or broken invariants remain.

## Verification

- **macOS (after every stage and at close-out):** `bun run format`, `bun run check`, `bun run codegen:ipc --check`, `bun run test:ts`, `bun run test:cargo`, `git status -uall`, and README check.
- **Windows (at close-out if the Windows laptop is reachable via Rex):** `bun run check` and `bun run test:cargo`.
- **Live app (user or `bun run test:e2e`, ask before running):** Two-window split-pin transitions, Clear/Archive with active split and peek, cross-profile drag and page reload, Mini Wren full screen and sole-window close, Windows popup menu/context-menu keys/DevTools close, Stack rows, and importing spaces with keycap emojis.
