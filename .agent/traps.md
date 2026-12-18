# Wren Browser traps

Non-obvious failure modes in Wren Browser's renderer, main process and build tooling. Look here when something fails or looks wrong in a way that makes no sense. Add new entries when a cause took real debugging. Delete entries once the cause is gone.

For Wren Runtime and Chromium traps, check `.wren/runtime/AGENTS.md` and `.wren/runtime/docs/`.

## Renderer and UI

- **A popover slides as its trigger is pressed.** Press-scale animations resize the box the popover hangs off. Use `Button` for triggers, because it reports its resting bounds through `restingBox` in `src/renderer/components/ui/press.ts` when Radix sets `aria-haspopup`. Any non-`Button` trigger must do the same or skip size animation.
- **A menu, tooltip or dialog turns dark over a dark space while macOS is light.** A space's light or dark scheme covers only the window, sidebar and cards. Floating surfaces over the window follow the system appearance. Give them `data-scheme="system"` (see `src/renderer/index.css`) or use a wrapper in `src/renderer/components/ui/` that already sets it.
- **A component paints over a flying download badge.** Download badges animate across the whole window from `document.body`. Any component that orders internal parts with `z-index` must put `isolate` on its own box so its `z-index` values stay local. Only full-window surfaces such as menus, dialogs, toasts and the omnibox take a window-wide `z-index`.
- **React Compiler silently skips memoising a component or hook.** Patterns such as writing a ref during render or unsupported syntax like `??=` cause the compiler to emit the function unmemoised with no Vite build error, hurting 200-tab sidebar performance. `scripts/check-compiler.ts` (run by `bun run check`) catches every skip in `src/renderer/components/sidebar/` and `src/renderer/state/`.
- **Sidebar renders regress across 200 tabs.** `src/renderer/state/tabs.ts` and `src/renderer/state/browser.tsx` use an external store (`useSyncExternalStore`) so per-tab updates render one row and selection changes render two. Pulling tab fields back into a single React context breaks `bun run test:perf`.
- **`bun run check` flags a UI string as unread even though the code uses it.** `scripts/strings.ts` finds usages by scanning for the whole path from `strings` (`strings.file.group.key` in TS, `strings::file::group::KEY` in Rust). Never destructure `strings` or import a sub-module inside `crate::app::strings`.

## Main process and Wren Runtime

- **Changing a Browser, tab or popover inside a Chromium callback fails.** `popover`, `context_menu`, `fullscreen`, `quit_prompt` and `quit_committed` run while Chromium waits, and mutating Browsers, tabs or popovers there returns an error. Answer at once and defer that work with `MainThread::later`.
- **A tab stays open with no row in the sidebar.** `src/main/tabs/roles.rs` is the sole table of what each tab is (listed, placeholder, pin, peek or leaving). Never track roles in a second place and never read Chromium's pinned flag to infer a role. List indices in `src/main/tabs/` count only listed tabs and convert to Browser indices only when placing a tab. `bun run test:drags` fails if any open tab has no row.
- **A window or space disappears before a page's "Leave site?" finishes.** Closing a tab or Browser is a request to Chromium, and `beforeunload` can keep it open. Wait until the Browser actually closes before removing a window or space, and release a leaving pin tab if it stays open (`src/main/pins/mod.rs`).
- **Closing the omnibox or find bar immediately reopens the omnibox.** Calling `give_back_keyboard` on a New Tab page causes Chromium to request location-bar focus again. `give_back_keyboard` in `src/main/ipc/mod.rs` intentionally skips New Tab pages.
- **IPC payload shapes can drift silently between Rust and TypeScript.** `scripts/check-boundaries.ts` checks message-name parity between `src/main/ipc/` and `src/renderer/ipc/`, though payload fields, types and camelCase renames are paired by hand with no schema codegen. Check both files whenever changing payloads. Note that `migrate.progress` currently emits directly from `src/main/onboarding.rs` and `src/main/import/run.rs` rather than `src/main/ipc/`.
- **Passing `!Send` state or callbacks across `wren::post_to_main_thread`.** `wren::post_to_main_thread` requires `Send + 'static`, so `Rc<State>`, `SchemeRequest` and main-thread callbacks cannot move into it directly. Wrap them with `MainOnce` or `MainHandle` from `src/main/app/main_thread.rs` instead of stashing them in a `thread_local!`; all main-process state lives explicitly on `State` ([src/main/README.md](../src/main/README.md)).

## Builds, tests and releases

- **Bare `cargo check` fails on a fresh checkout.** `src/main/app/strings.rs` is generated and gitignored. Run `bun run check` or `bun run test:cargo`, both of which run `scripts/strings.ts` first.
- **`cargo test` fails to load Wren Runtime's framework.** A test binary sits outside `Wren.app`, so `.cargo/config.toml` sets `DYLD_FRAMEWORK_PATH` to `.wren/runtime`. Run `bun run test:cargo`, and never copy or symlink the framework into `target/`.
- **Local Stable or Beta builds keep prompting for the Keychain, or passkeys stop working locally.** Ad hoc builds get a new signature on every rebuild, which makes macOS re-prompt for "Wren Safe Storage", and ad hoc signing strips the passkey entitlement and provisioning profile. Use the Dev channel for local work. See [docs/development.md](../docs/development.md#build-channels) when testing passkeys locally.
- **`chrome://` restyles silently revert after a Chromium upgrade.** Renamed Chromium CSS variables, parts or custom elements cause no runtime error. `scripts/check-chrome-pages.ts` (run by `bun run check`) parses `resources.pak` to catch broken selectors and properties.
- **Sparkle stops calling an updater delegate method after a Sparkle bump.** Sparkle skips optional Objective-C methods whose names changed without logging an error. Compare `SPUUserDriver` and `SPUUpdaterDelegate` headers against `src/main/platform/macos/updater/` whenever updating `scripts/sparkle.ts`.
