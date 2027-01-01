# Main process (`src/main/`)

Architecture guide, call-direction rules and invariants index for the Rust main process. Read this and the relevant folder `README.md` before adding a file, a `State` field or a cross-folder dependency. See [AGENTS.md](../../AGENTS.md) for general project rules.

## Top-level layout

`src/main/` is organised into four groups:

1. **Core (`app/`).** `State`, app startup, Wren Runtime's `App` callbacks, derived `PageWindow` queries (`PageKind`), release channel, main-thread wrappers and generated UI strings. Callbacks route events to features and do not hold feature rules.
2. **Features (`features/`).** All browser behaviour, one module per user-facing feature (or cohesive group of small items). Each feature owns its rules, its state struct on `State` and its public actions.
3. **Automated runs (`testing/`).** Dev-only support for `bun run test:perf`, `bun run test:e2e` and `bun run shots`.
4. **Layers.** Five modules that interface with everything outside the main process:

| Layer                             | Responsibility                                                         |
| --------------------------------- | ---------------------------------------------------------------------- |
| [`db/`](db/README.md)             | SQLite database and on-disk state                                      |
| [`ipc/`](ipc/README.md)           | `wren://` page calls, events and per-window delivery caches (`Told`)   |
| [`menus/`](menus/README.md)       | Native menu descriptors (main menu, Dock/app icon menu, context menus) |
| [`pages/`](pages/README.md)       | Serving `wren://` pages, icons, artwork and tab previews               |
| [`platform/`](platform/README.md) | OS-specific APIs and native windows behind cross-platform interfaces   |

### Features (`features/`)

| Feature                                        | Owns                                                                                                                |
| ---------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| [`analytics/`](features/analytics/README.md)   | Usage counts, PostHog batching and crash reporting                                                                  |
| `clipboard.rs`                                 | Writing links to the system clipboard (keeping incognito links out of clipboard history)                            |
| [`commands/`](features/commands/README.md)     | Typed main-menu/shortcut command IDs, front-window enablement (`Front`), startup buffering and dispatch             |
| [`downloads/`](features/downloads/README.md)   | Download shelf/Library lists, thumbnails, actions and file dragging                                                 |
| [`extensions/`](features/extensions/README.md) | Shipped extensions (ad blocker, Wren Components), profile eligibility and extension action buttons                  |
| [`import/`](features/import/README.md)         | Reading and importing data from other browsers                                                                      |
| [`omnibox/`](features/omnibox/README.md)       | Omnibox queries, opening suggestions/bangs, pedals, keyboard focus hand-off and `WindowOmnibox` state               |
| `onboarding.rs`                                | First-run onboarding `PageWindow`, applying choices and launching `State::start`                                    |
| `page_info.rs`                                 | Site permission and action dispatch for the page info popover                                                       |
| [`peeks/`](features/peeks/README.md)           | Peek tabs opened in front of a backing tab until closed, expanded or split                                          |
| [`pins/`](features/pins/README.md)             | Favourites, space pins, folders and open pin tabs                                                                   |
| [`popovers/`](features/popovers/README.md)     | Chromium `App::popover` UI drawn by Wren (toasts, find bar, permission prompts)                                     |
| [`profiles/`](features/profiles/README.md)     | Creating, renaming and deleting profiles; syncing Password Manager and Autofill                                     |
| `quit_warning.rs`                              | Warn Before Quitting prompt (`App::quit_prompt`) and sole owner of the quit-warning setting                         |
| `recovery.rs`                                  | What the user is asked and told when the database did not open as they left it                                      |
| [`settings/`](features/settings/README.md)     | Single write path for persisted settings, Settings `PageWindow` and default-browser state                           |
| [`shortcuts/`](features/shortcuts/README.md)   | Shortcut table, user customisations and Wren Runtime shortcut list generation                                       |
| [`sidebar/`](features/sidebar/README.md)       | Sidebar persistence, drag/drop resolution (`items/`) and cross-window/cross-profile moves                           |
| `spaces.rs`                                    | Space CRUD, ordering, deletion and space-change broadcasts                                                          |
| `tab_switcher.rs`                              | What ⌃Tab does, the switcher's state and global modifier-release watching                                           |
| [`tabs/`](features/tabs/README.md)             | Tab lifecycle, roles, listed-index moves, groups, splits, rows, closes, history, previews, auto-PiP and input locks |
| `updates.rs`                                   | Update checks, downloads, About status, update card state and quit-time install                                     |
| `visualiser.rs`                                | The Browser Visualiser, a development window that shows every window, Browser and tab                               |
| [`windows/`](features/windows/README.md)       | Chromium-hosting windows (`BrowserWindow`, Mini Wren, undocked DevTools), spaces/Browsers, sessions and layout mode |

## Where new code goes

Check these in order and stop at the first match:

1. **`State`, startup, Wren Runtime callback routing or derived `PageWindow` queries?** Put it in `app/`.
2. **Only translating to or from an external boundary (pages, native menus, SQLite/files, `wren://` assets, OS APIs)?** Put it in the matching layer.
3. **Otherwise it is browser behaviour.** Put it in the owning feature under `features/`. When two features interact, put the decision in the feature whose rule is being applied and call the other to execute it (for example, `sidebar/items/` decides what a drop means, and `tabs/` or `pins/` executes it).

If code would still be needed when triggered from a keyboard shortcut, a menu, Chromium or startup, it is behaviour and belongs in `features/`, not a layer.

Wren Runtime is not a layer. Cross-platform calls to Wren Runtime belong in `features/`. Only behaviour that differs by OS goes in `platform/`.

## Call direction

1. `app/` calls `features/`, `testing/` and layers.
2. `features/` call other `features/`, `testing/` and any layer.
3. `ipc/` and `menus/` call `features/`, `pages/`, `platform/` and read `db/`. `ipc/` may also call `menus/` to show context/popup menus. `menus/` never calls `ipc/`.
4. `db/`, `pages/` and `platform/` call no features and no other layers.
5. No layer calls into `app/` functions. Layers may import only `app::State`, `app::strings`, `app::channel` and `app::main_thread`.

`scripts/check/boundaries.ts` (run by `bun run check`) enforces rules 3 to 5, `contract!` completeness in `ipc/`, and platform isolation below.

## Platform isolation

macOS builds never compile Windows-only code and vice versa.

1. **No platform `#[cfg]` outside `platform/macos/`, `platform/windows/`, `platform/mod.rs`, `main.rs` and `lib.rs`.** Ask `platform/` for OS-specific constants or functions instead. Enforced by `scripts/check/boundaries.ts`.
2. **Runtime `cfg!()` is allowed only when both branches compile on every OS** (such as `shortcuts::Platform::CURRENT` or `import/sources.rs`), so unit tests cover both platforms everywhere.
3. **Build `#[cfg]` attributes (`test`, `debug_assertions`) are allowed anywhere.**

## Core rules

- **One state struct per stateful module.** Every feature that keeps runtime state defines one struct held as one field on `State`. `State` keeps nothing from `ipc/`.
- **Per-window state stays on `BrowserWindow`.** A module's per-window state is one opaque type owned by that module, held as a field on `BrowserWindow`, and cleaned up automatically on drop (RAII). Callers outside the owning module do not reach into its internal fields.
- **Actions are module functions `feature::action(state, ...)`.** Only `app/mod.rs` defines methods on `State`. A single action owns all follow-up work (saving, broadcasting, analytics) so pages, menus, shortcuts and Chromium behave identically.
- **One funnel per stateful primitive.** When a Chromium or database mutation carries pre-work (peek expansion, broadcasts, side effects, analytics) or cleanup, wrap it in one owning function taking an options struct rather than N parallel helpers, and never call the raw primitive outside it. Keep the pre-change request path distinct from the post-change confirmation path (`app/callbacks.rs::changed`).
- **Never count twice or in a translation layer.** The action requested by a person records analytics once. Internal app steps do not record. The sole IPC exception is `ipc/analytics.rs`, which receives page-only UI events (`LibraryOpened`).
- **One file until a feature needs two.** Small single-file features stay as `features/<name>.rs` rather than one-file folders.
- **`windows/` owns Chromium-hosting windows.** Pure `wren://` windows without a Chromium `Browser` (`Settings`, `Onboarding`, `Visualiser`) belong to their own feature and are built on `platform::PageWindow`. Cross-window queries use `app::for_each_page_window` and `app::with_ui_devtools_page` (`PageKind`) instead of duplicating window references.

## Invariants index

Check this table before touching any of these areas. Full details live in each owning folder's `README.md`.

| Invariant                                                                                                                                                                                  | Single source of truth                                                                      | Enforced by                                                                           |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------- |
| Tab roles (`Listed`, `Placeholder`, `Pin`, `Peek`, `Leaving`) are tracked in one table; never infer role from Chromium's pinned flag or call raw `set_pinned`                              | `features/tabs/roles.rs::Roles` (pin sync in `features/pins/settle.rs::settle`)             | `scripts/check/boundaries.ts`, debug check (`ipc/tabs.rs::role_for_page`), `test:e2e` |
| Public tab indices count listed tabs only and convert to Browser indices in one place                                                                                                      | `features/tabs/list.rs::at_list`                                                            | Unit tests, review                                                                    |
| Every browser window is removed through one cleanup path, only after its Browsers close, and every `open_browser` waiter is answered                                                       | `features/windows/close.rs::remove`, `features/windows/browsers.rs::with_browser_of`        | `pub(super)` (`Windows::remove`), unit tests, review                                  |
| Every pin shape change (`set_split`, `split_to_tab`, `tab_to_split`) reconciles claims across every Browser                                                                                | `features/pins/open.rs`                                                                     | `scripts/check/boundaries.ts`, unit tests (`pins/open.rs`), review                    |
| Every tab close request goes through one pre-close gate (peeks, forced close); confirmed closes and closed Browsers settle in one path each                                                | `features/tabs/closes.rs::try_close_then`, `features/tabs/mod.rs::{changed,browser_closed}` | `scripts/check/boundaries.ts`, review                                                 |
| Visible tabs (`shown`: active tab, split partner, and backing tabs behind a peek) have one definition across Clear, Archive, Unload and Previews                                           | `features/tabs/mod.rs::shown`, `features/tabs/unused.rs`                                    | Unit tests, review                                                                    |
| Closing a tab, pin, space or window is async (`beforeunload` can cancel); remove state only after Chromium confirms                                                                        | `features/windows/close.rs`, `features/pins/closing.rs`, `features/spaces.rs::delete`       | `scripts/check/boundaries.ts` (`Browser::close_all`), review                          |
| Every `QuitPrompt` handed to Wren is answered, even if its target window closes                                                                                                            | `features/quit_warning.rs::ask` / `window_closing`                                          | Review                                                                                |
| Re-entrant Chromium callbacks (`popover`, `context_menu`, `fullscreen`, `quit_prompt`, `quit_committed`) never mutate Browsers/tabs/popovers synchronously; defer with `MainThread::later` | `app/callbacks.rs` and called features                                                      | Wren Runtime returns error                                                            |
| Every `Browser` Chromium opens is either adopted by a window or closed immediately                                                                                                         | `features/windows/browsers.rs::place_opened`, `features/windows/mini_wren/mod.rs::show`     | Review                                                                                |
| At most one `Browser` is in front per window                                                                                                                                               | `features/windows/window/mod.rs::BrowserWindow::switch_to`                                  | Review                                                                                |
| Cached tab state in every window is invalidated before any page is told of changes                                                                                                         | `app/callbacks.rs::changed` -> `ipc::forget_changed`                                        | Review                                                                                |
| Never hold a `RefCell` borrow across a Wren Runtime call or callback                                                                                                                       | All main-process modules                                                                    | Runtime panic, review                                                                 |
| Stack layout rows are independent of Chromium tab groups                                                                                                                                   | `features/tabs/rows.rs::Rows`                                                               | Unit tests, review                                                                    |
| Command IDs are persisted on disk and matched by the renderer; never rename an existing ID                                                                                                 | `features/commands/id.rs::FixedCommand::id`                                                 | Unit tests (`shortcuts/commands.rs`, `commands/id.rs`)                                |
| All settings writes and Warn Before Quitting writes go through one owner each                                                                                                              | `features/settings/mod.rs::update`, `features/quit_warning.rs::set_enabled`                 | `scripts/check/boundaries.ts`                                                         |
| Analytics sends only typed `Event` variants (never URLs, titles or user text) and sends nothing in Dev or test runs                                                                        | `features/analytics/event.rs::Event`, `features/analytics/mod.rs`                           | Type system, unit tests                                                               |
| Platform-specific crates and `#[cfg]` stay inside `platform/{macos,windows}/`                                                                                                              | `platform/mod.rs`                                                                           | `scripts/check/boundaries.ts`                                                         |
| Every IPC call and event is declared once in `contract!` and matches `src/renderer/ipc/client.ts`                                                                                          | `ipc/contract.rs::contract!`                                                                | `scripts/check/boundaries.ts`, `bun run codegen:ipc --check`                          |
