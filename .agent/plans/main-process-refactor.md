# Main process refactor, structure cleanup and invariants

## Progress and current state

- **Status:** completed (all 7 stages implemented; pending Windows verification and optional close-out).
- **Starts from:** `26b8e459` on `main`. Commits so far: `fa7748f3`, `449282be`, `693aed42`, `edc6d8eb`, `10f1a11b`, `fa35eab0`, `f8e53f44`, `2c747413`, `10b896b9`, plus Stage 7 commit.
- **Next step:** Verify on Windows, offer second-model structure review, and close out.

## Goal and non-goals

**Today.** `src/main/` has 31 top-level entries (core, 5 layers, 14 part folders and 9 loose `.rs` files). Real structural problems and bugs hide behind that layout: windows are removed via three inconsistent paths in `windows/close.rs` (creating a macOS quit-prompt stall when `quit_warning::ask` picks a closing window); `app/callbacks.rs` has a startup command-ordering flaw; `State` splits `windows/` across 5 fields and `settings/` across 2 raw fields; `menus/main_menu/front.rs` holds command enablement (`Front`) and `menus/` relies on a `boundary-rules.ts` backdoor to `app::commands::menu_command`; command IDs are 36 raw strings plus 2 prefixes; Warn Before Quitting is written in 3 places and settings in 4; `windows/changes.rs` reaches into `ipc::Told` internals; `tabs/mod.rs` is 900 lines; and the READMEs use hard-to-read prose that hides invariants.

**After.** One window-removal path and fixed quit/startup bugs. One `State` field per part and one opaque per-window state struct per part on `BrowserWindow` (dropped with the window via RAII). Typed `commands/` part with zero `boundary-rules.ts` exceptions. One write path each for settings and quit warning. Clean `tabs/` split with `list.rs` owning the listed-index invariant. Clean `src/main/` root (`app/`, `features/`, `testing/`, plus the 5 layers). All `src/main/**/README.md` files rewritten in plain English with an explicit **Invariants** index and per-folder invariant tables naming `file::symbol` and enforcement.

**Stays out.** User-visible behaviour changes (except the Stage 1 bug fixes), renderer changes, `platform/` internals, `import/` internals, `Db::open` in-memory fallback (documented in `db/README.md` only), and moving `ipc/window.rs::window_shown` (serves onboarding's `app_opened` timing).

## Read first

- `AGENTS.md`, `.agent/workflow.md`, `.agents/skills/writing/SKILL.md`.
- `src/main/README.md` and every subfolder `README.md` in `src/main/`.
- `src/main/app/{mod,callbacks,commands}.rs`, `src/main/windows/{close,changes,open,devtools,mod}.rs`, `src/main/windows/window/mod.rs`, `src/main/windows/mini_wren/commands.rs`, `src/main/tabs/{mod,roles,groups,closes}.rs`, `src/main/menus/main_menu/{mod,front,popup}.rs`, `src/main/ipc/{window,settings,perf,told}.rs`, `src/main/settings/mod.rs`, `src/main/profiles/filling.rs`, `src/main/onboarding.rs`, `src/main/quit_warning.rs`, `src/main/omnibox.rs`, `src/main/perf.rs`, `scripts/check/boundary-rules.ts`.

## Decisions

1. **Branch and verification timing (settled):** ignore unmerged branches (`plugins`, etc.) and proceed straight through all 7 stages on `main` from `26b8e459`.
2. **Settled architecture rules (committed in their own commits after Stage 3 and in Stage 7):**
   - **Per-window state rule (no exceptions):** a part's per-window state is one opaque type owned by that part, held on `BrowserWindow`, and dropped with it (preserves RAII cleanup for `PixelWatch`, `WindowInputLocks`, `WindowOmnibox`, `PageCounts` and `Told`).
   - **Zero `menus/` backdoor:** `commands/` is a feature, so `menus/` calling `commands::menu_command` follows layer rule 2 with no `boundary-rules.ts` exception.
   - **Root layout:** all browser features move under `src/main/features/` (keeping `quit_warning.rs`, `page_info.rs` and `clipboard.rs` as their own files inside `features/`); dev-only perf/e2e/shots code moves to top-level `src/main/testing/` (`ipc/perf.rs` stays in `ipc/` for `contract!`).
   - **README standard:** plain engineering English, explicit **Invariants** index in `src/main/README.md` and **Invariants** section in each folder that owns one (`file::symbol` + enforcement: type, check, test or review).

## Where it lands

| Piece                                       | Home                                   | Why / source of truth                                                                                                                                                                                                                                              |
| ------------------------------------------- | -------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Window removal cleanup                      | `windows/close.rs::remove`             | Single removal path before dropping `BrowserWindow`; fixes quit-prompt stall                                                                                                                                                                                       |
| `Windows`, `SettingsState`, `Onboarding`    | One field each on `State`              | `Windows` owns `devtools` (first, for drop order), `mini_wrens`, `restoring`, `held_tabs`; `SettingsState` (avoids `db::Settings` clash) owns `window`, `default_browser`                                                                                          |
| `omnibox::WindowOmnibox`                    | Field on `BrowserWindow`               | Replaces 2 raw fields + 5 omnibox methods on `BrowserWindow`; clears query on Browser close without `stop_omnibox`                                                                                                                                                 |
| `ipc::forget_changed`, `ipc::has_new_tab`   | `src/main/ipc/`                        | Stops `windows/changes.rs` reading `window.told.tabs` internals                                                                                                                                                                                                    |
| `commands/` (`id.rs`, `front.rs`, `mod.rs`) | `features/commands/`, `State.commands` | Single source of truth for typed `AppCommand` (`const fn id()` for fixed IDs + data variants for `Space`/`Favorite`/future `plugin:`), `Front` enablement, `pending_menu_commands` and dispatch; `mini_wren/commands.rs` stays in `mini_wren/` taking `AppCommand` |
| Quit-warning setting & settings writes      | `quit_warning.rs`, `settings/mod.rs`   | One write path each (covering `toggle_address_bar`, `onboarding::finish`, `profiles/filling.rs`)                                                                                                                                                                   |
| Tab list, groups, uncounted closes          | `tabs/{list,groups,closes}.rs`         | `list.rs` owns `listed`, `at_list`, `runs` and list moves; `closes.rs` gets `close_uncounted`                                                                                                                                                                      |
| Dev/e2e/shots runner                        | `src/main/testing/`                    | Splits `perf.rs` into run config/output, `PageCounts` and menu-text helpers; ships in binary, active in Dev builds only                                                                                                                                            |

## Stages

Each stage ends in a working app, green checks and one commit (Stage 1 is two `fix:` commits; Stage 3 has a follow-up rule commit; Stage 6 is two commits).

1. **Bug fixes (`fix:` commits).**
   - Unify the three `state.windows.remove` paths in `windows/close.rs` into one `remove` helper (cleanup before remove, early return if already gone, keep `windows::forget` separate, keep `mt.later` for no-browser close and early `window_closing`/`forget_crossing` in `close()`). Fix `quit_warning::ask` to filter `!window.is_closing()` inside the `last_used` search and check `asks(&state, id)` before showing the deferred dialog.
   - Fix startup command ordering in `app/callbacks.rs`: buffer if `ui_profile` is unset or the queue is non-empty, never buffer `QUIT`, and correct the comment.
2. **State and per-window ownership (`chore:`).** Fold `Windows` (`devtools` first), `SettingsState` and `Onboarding` into one `State` field each; have `menus/` use accessors instead of raw fields. Move `count_crashes` from `windows/open.rs` to `analytics/` so `onboarding` and `settings/window` drop their `windows` dependency. Group `omnibox` per-window fields into `omnibox::WindowOmnibox` on `BrowserWindow`. Wrap `window.told.tabs` access behind `ipc::forget_changed` and `ipc::has_new_tab`. Add a stateless `PageKind`-tagged derived query helper (`active_page_window`, `for_each_page_window`) for UI DevTools, Reload UI and `quit_committed` (leaving `close_other_key_window` untouched so ⌘W still closes Settings).
3. **Typed `commands/` part + rules commit (`chore:`).** Move `app/commands.rs` and `menus/main_menu/front.rs` into `commands/` with typed `AppCommand`, `Front` owned by `commands/` (`menus/` queries changes), `pending_menu_commands`, `shortcut()` and typed dispatch into `mini_wren/commands.rs` (preserving `canvas_step` before Move Tab Up/Down). Verify on Windows. Immediately follow with a dedicated rules commit updating core rules 1 & 4 and removing the `menus -> app::commands` backdoor from `scripts/check/boundary-rules.ts` and its tests.
4. **Settings and quit-warning ownership + error hygiene (`chore:`).** Give `quit_warning` the sole read/write path for Warn Before Quitting. Route `toggle_address_bar`, `onboarding::finish` (removing duplicate `filling::set`, noting analytics caveat) and `profiles/filling.rs` through `settings::update` with explicit `mt: MainThread`. Replace the 9 `fn failed` copies with `error.to_string()` (leaving `import/run.rs` user-facing notes alone), and remove the 3 clean `MainThread::get()` calls (`updates.rs`, `settings/mod.rs`, `ipc/update.rs`).
5. **Split `tabs/mod.rs` (`chore:`).** Move group helpers into `tabs/groups.rs`, uncounted close helpers into `tabs/closes.rs` (`close_uncounted`), and `listed`/`at_list`/`runs`/moves into `tabs/list.rs`.
6. **Clean up `src/main/` root (`chore:`, two commits).**
   - Pure move of all browser parts under `src/main/features/` (fixing the two test `include_str!` paths in `shortcuts/commands.rs` and `import/land/spaces.rs` and updating `../README.md` links).
   - Move `perf.rs` into top-level `src/main/testing/` (config/output, `PageCounts`, menu-text helpers; `PageCounts` stays on `BrowserWindow`, `ipc/perf.rs` stays in `ipc/`).
7. **Rewrite READMEs and add Invariants registry (dedicated docs/rules commit).** Rewrite `src/main/README.md` (with the cross-cutting **Invariants** index) and every subfolder `README.md` in plain English, documenting every real invariant by `file::symbol` and enforcement (including single window-removal path, every quit prompt answered, command IDs shared with `renderer/state/shortcuts.ts`, no `RefCell` borrow across Runtime calls/callbacks, `forget_changed` before telling pages, `tabs/roles.rs` + `pins::settle` pinning, listed-index conversion in `tabs/list.rs`, and the per-window state rule). Update `AGENTS.md` paths while staying near 1,250 words.

## Verification

- **macOS (this Mac), every code stage:** `bun run check && bun run test:cargo && bun run format`.
- **Rules/README commits (after Stage 3 and Stage 7):** `bun run check && bun run test:ts && bun run format`, plus verify every path named in READMEs exists.
- **Windows (the Windows laptop):** `bun run check && bun run test:cargo` after Stage 3 (popup menu and commands) and after Stage 7 (full refactor).
- **User tries in the app (after Stage 7):** close a window with "Leave site?" while pressing ⌘Q; open/switch/close tabs, pins, peeks and splits; open Settings (verify ⌘W closes Settings), Onboarding (Reset Onboarding) and Mini Wren; run main-menu commands, shortcuts (Stack mode + Windows popup menu), UI DevTools and Reload UI; toggle Warn Before Quitting, address bar and Password Manager; quit with multiple windows open.
- **Optional before closing:** offer a second-model structure review (`.agents/skills/structure-review/SKILL.md`), and ask before running `bun run test:e2e`.
