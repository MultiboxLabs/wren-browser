# Windows foundation

## Progress and current state

- **Status.** completed
- **Completed commits.**
  - `517f564` `chore: fix windows tooling, line endings, and cross-platform tests`
  - `1c3f8cc` `feat: implement windows platform core, stubs, and win32 window layer`
  - `166b24a` `chore: add windows ci matrix, lib build target, and update docs`
  - Close-out commit: archived plan to `.agent/plans/completed/windows-foundation.md`, checked off Plan 1 in `WINDOWS_CHECKLIST.md`, and recorded DWM ghost-button findings in `.agent/traps.md`
- **Settled decisions.**
  1. Spike Windows 11 `DWMWA_SYSTEMBACKDROP_TYPE` in Stage 3 with a solid theme-aware light/dark window background fallback. Keep real `WS_OVERLAPPEDWINDOW` frames (custom title bar via `WM_NCCALCSIZE`, not `WS_POPUP`) so native drop shadows, rounded corners, animations, and Aero Snap stay intact.
  2. Keep Mini Wren (`WindowKind::Panel`) as a normal top-level window (no `WS_EX_TOOLWINDOW`, no `WS_EX_NOACTIVATE`) so it appears on the taskbar and in Alt-Tab and keeps normal window shadows.
  3. Matrix `check` and `test` in `.github/workflows/ci.yml` across `[macos-latest, windows-latest]`.
- **Findings.**
  - Windows host has Visual Studio Community 2026 (MSVC + bundled CMake), Bun 1.4.5, Rust `stable-x86_64-pc-windows-msvc` (with `rustfmt` and `clippy`), and `wren 0.8.0`. `bun install` and `wren install` succeeded, linking `.wren/runtime` to `0.8.0/windows-x64`.
  - `aws-lc-sys 0.48.0` and bundled `rusqlite` (`libsqlite3-sys 0.41.0`) compile on Windows x64 with MSVC and bundled CMake without needing a separate NASM install.
  - `sha1` is only used by `src/main/platform/macos/secrets.rs`, so moving it to `[target.'cfg(target_os = "macos")'.dependencies]` removes the unused-dependency warning on Windows.
  - Passing `--lib` to `cargo build` on Windows in `scripts/build.ts` and `scripts/dev.ts` skips the unused macOS binary target and eliminates Cargo's `wren_browser.pdb` filename collision warning.
  - Verified `bun run check` (0 warnings), `bun run test:ts` (95 tests), `bun run test:cargo` (198 tests), `bun run build` (`Wren\Wren.exe` bundled cleanly), `dumpbin /dependents target\release\wren_browser.dll` (no `vcruntime140.dll` import — only standard Windows system DLLs + `chrome.dll`), and `dist\LICENSES\third-party.txt` (all `windows*` crate licences collected).
  - User smoke-tested `Wren\Wren.exe` on Windows and confirmed it boots and works. Live observations carried into Plan 2 (`windows-chrome`): (1) verify whether `DWMWA_SYSTEMBACKDROP_TYPE` + `DwmExtendFrameIntoClientArea(-1)` actually shows through `transparent: true` web views or should use a solid fallback, and (2) `DwmExtendFrameIntoClientArea(-1)` exposes unclickable DWM ghost caption buttons behind transparent top-right areas on Settings and Onboarding windows; Plan 2 will draw React window control buttons with a native layered `HTMAXBUTTON` overlay (mirroring `wren-web-sample`).
- **Next step.** Plan 2 (`windows-chrome`, Iterative mode).

## Goal and non-goals

Today Wren Browser compiles and runs only on macOS (`src/main/platform/macos/`). After this plan, Wren Browser compiles, passes checks and unit tests, builds `Wren\Wren.exe`, and boots a usable Win32 window on Windows x64 (`x86_64-pc-windows-msvc`), with Windows checks running in CI.

Non-goals for this plan:

- Windows Window Control buttons, Snap Layouts maximize overlay, menu bar replacement, `F11` fullscreen shortcut, and Windows CSS/DPI polish (Plan 2, `windows-chrome`).
- Native Windows implementations of `apps`, `files`, `installed_apps`, `keyboard`, `secrets`, `shortcut`, and Windows browser import sources (Plan 3, `windows-integrations`).
- Windows auto-updater, E2E/perf runner ports, installer, code signing, and release publishing (deferred).

## Read first

- `WINDOWS_CHECKLIST.md`: master inventory of Windows port work; Plan 1 defines this plan's scope.
- `src/main/platform/mod.rs` and `src/main/platform/*.rs`: platform interface and capability constants that `src/main/platform/windows/` must satisfy.
- `src/main/platform/macos/window/`: reference behaviour for `PageWindow`, `DevToolsWindow`, `close_other_key_window`, frame math, full screen, and pointer watching.
- `.wren/runtime/samples/wren-web-sample/host/src/platform/windows/`: Wren Runtime 0.8.0 Win32 reference host (`mod.rs`, `window.rs`, `caption.rs`).
- `Cargo.toml` and `.cargo/config.toml`: crate dependencies and `+crt-static` target flag.
- `scripts/platform.ts`, `scripts/strings.ts`, `scripts/check-boundaries.ts`, `scripts/notices.ts`, and `vite.config.ts`: cross-platform build, check, and dev scripts.
- `src/main/import/snapshot.rs`, `src/main/windows/open_urls.rs`, `src/main/analytics/crashpad.rs`, and `src/renderer/components/sidebar/dropped-address.ts`: cross-platform bugs that fail tests or break core behaviour on Windows.
- `.github/workflows/ci.yml` and `.github/actions/wren-runtime/action.yml`: CI jobs and Windows runtime install action.

## Decisions

1. **Window backdrop behind `transparent: true` web views.** **Settled:** Spike Windows 11 `DWMWA_SYSTEMBACKDROP_TYPE` in Stage 3, with a clean solid theme-aware light/dark window background fallback for Windows 10 or if Chromium's `transparent: true` child `HWND` does not compose cleanly. All page windows stay real `WS_OVERLAPPEDWINDOW` windows (custom client-drawn title bar via `WM_NCCALCSIZE`, not borderless `WS_POPUP`) so native Windows 11 drop shadows, rounded corners, animations, and Aero Snap remain intact.
2. **Mini Wren (`WindowKind::Panel`) taskbar and Alt-Tab visibility.** **Settled:** Keep `WindowKind::Panel` as a normal top-level `WS_OVERLAPPEDWINDOW` (no `WS_EX_TOOLWINDOW` and no `WS_EX_NOACTIVATE`) so users can find open Mini Wren windows on the taskbar and in Alt-Tab, while empty New Tab Mini Wrens still auto-close on focus loss (`window_left`).
3. **Windows CI job structure.** **Settled:** Matrix the existing `check` and `test` jobs in `.github/workflows/ci.yml` across `[macos-latest, windows-latest]`.

## Stages

### Stage 1: Repo hygiene, Windows tooling, and cross-platform fixes

1. Add `.gitattributes` (`* text=auto eol=lf`) so Windows `core.autocrlf=true` does not break Prettier and `bun run format`.
2. Add `/Wren/` (anchored Windows `wren bundle` output folder) to `.gitignore`.
3. Fix mixed path separators in `scripts/strings.ts` (`catalogDir`, `tsOut`, `rustOut`, and `walk` using `path.join`) so `vite.config.ts`'s `file.startsWith(catalogDir)` watcher hot-reloads string edits on Windows.
4. Add `scripts/test-cargo.ts` and wire `package.json`'s `test:cargo` script to run it: on Windows, prepend `.wren/runtime/runtime` to `PATH` before spawning `cargo test` so test binaries find Wren Runtime's DLLs (Cargo `[env]` replaces `PATH` instead of appending).
5. Fix the four cross-platform bugs that block Plan 1:
   - `src/main/import/snapshot.rs`: change the live `glance()` test filename to `history #1 100%.sqlite` (Windows rejects `?` in filenames), keeping `?` coverage in pure `immutable_uri()` tests.
   - `src/main/windows/open_urls.rs`: gate the macOS `Some` assertions in `takes_the_sending_app_only_from_an_app_with_an_id` with `#[cfg(target_os = "macos")]` and assert `None` on non-macOS (`RunningApp::from_sender()` returns `None` on Windows).
   - `src/main/analytics/crashpad.rs`: scan `Crashpad/reports` alongside `pending` and `completed`, with a unit test covering `reports`.
   - `src/renderer/components/sidebar/dropped-address.ts`: convert Windows drive paths (`C:\...` to `file:///C:/...`) and UNC paths (`\\server\share\...` to `file://server/share/...`), with unit tests.
6. On the Windows checkout, verify native build prerequisites (MSVC Build Tools, CMake, NASM for bundled `rusqlite` and `aws-lc-sys`), run `bun install` and `wren install`, and run every Windows script path (`test:ts`, `strings`, `cn-tables`, `check-chrome-pages`, `check-compiler`, `check-boundaries`, `notices`), fixing any host-specific path issues.

### Stage 2: Crate wiring, `paths`, `system`, and temporary stubs

1. Add `[target.'cfg(target_os = "windows")'.dependencies]` in `Cargo.toml` with `windows = "0.62"` and the Win32 features needed for Plan 1.
2. Wire `#[cfg(target_os = "windows")] mod windows;` and `#[cfg(target_os = "windows")] use self::windows as current;` in `src/main/platform/mod.rs` (using `self::windows` avoids `E0659` ambiguity with the `windows` crate and passes `scripts/check-boundaries.ts`).
3. Create `src/main/platform/windows/mod.rs` exporting capability constants:
   - `QUITS_WITH_LAST_WINDOW = true`
   - `HAS_QUIT_WARNING = false`
   - `HAS_MAIN_MENU = false`
   - `HAS_NATIVE_WINDOW_BUTTONS = false`
4. Implement `src/main/platform/windows/paths.rs`: `data_dir` (`FOLDERID_LocalAppData` with `%LOCALAPPDATA%` fallback), `roaming_data_dir` (`FOLDERID_RoamingAppData` with `%APPDATA%` fallback), `home_dir` (`FOLDERID_Profile` with `%USERPROFILE%` fallback), and `resources_dir` (`current_exe().parent()`).
5. Implement `src/main/platform/windows/system.rs`: `OS_NAME = "windows"`, `os_version()` via `RtlGetVersion` from `ntdll.dll`, and `accent_colour()` from `HKCU\Software\Microsoft\Windows\DWM\AccentColor` (`#rrggbb` in sRGB, falling back to `#0078d4`).
6. Add clean compiling stubs for `src/main/platform/windows/{apps, files, installed_apps, keyboard, secrets, shortcut, updater}.rs` returning `None`, `false`, empty, or no-op until Plan 3 (and the deferred updater).

### Stage 3: Core Win32 window layer (`src/main/platform/windows/window/`)

Split into focused modules mirroring `src/main/platform/macos/window/` and Wren Runtime's Windows sample:

1. `mod.rs`: `PageWindow` as a real `WS_OVERLAPPEDWINDOW` (keeping native Windows 11 shadows, rounded corners, animations, and Aero Snap), Win32 window class registration with `IDR_MAINFRAME` icons, `State` lifetime (`WM_NCCREATE` to `WM_NCDESTROY`), content child window hosting Wren's `WebView` (`SetParent`/`SetWindowPos`), lifecycle (`open`, `show` once, `shower`, `hide`, `close`, `set_title`, `bring_forward`, `should_close`), detaching child `HWND`s to `HWND_MESSAGE` before `DestroyWindow`, `WM_ACTIVATE` child focus save/restore, `is_active` and `watch_active` (walking `GetActiveWindow` + `GW_OWNER`, deferred via `mt.later`), `watch_accent_colour` (`WM_SETTINGCHANGE` `"ImmersiveColorSet"` and `WM_DWMCOLORIZATIONCOLORCHANGED`), `set_dark` (`DWMWA_USE_IMMERSIVE_DARK_MODE`), Windows 11 rounded corners (`DWMWA_WINDOW_CORNER_PREFERENCE`), `set_active`, and `set_backdrop` (DWM backdrop spike with opaque fallback).
2. `caption.rs`: custom client-drawn title bar via `WM_NCCALCSIZE` (collapsing only the top title bar while keeping side/bottom borders and insetting top by `SM_CYSIZEFRAME + SM_CXPADDEDBORDER` when `IsZoomed`) and a transparent layered child overlay `HWND` (`WS_EX_LAYERED | WS_EX_NOREDIRECTIONBITMAP`) over the top resize edge (`HTTOP`/`HTTOPLEFT`/`HTTOPRIGHT`, hidden when maximized, full screen, or `WindowSize::Fixed`), structured so Plan 2 can add the `HTMAXBUTTON` overlay beside it.
3. `frame.rs`: `WindowSize::{Resizable, Fixed, FixedWidth}` (`WM_GETMINMAXINFO` min/max track sizes scaled by `GetDpiForWindow`), `WM_DPICHANGED`, `content_size` (logical DIPs), `cascade_from`, `place_as_asked`, `place_at_pointer`, `resize_from_top`, `restore_frame`, `restore_saved_frame`, `frame` (`GetWindowPlacement`/`SetWindowPlacement` persisting `rcNormalPosition`, deferring `SW_SHOWMAXIMIZED` until first `show()` so hidden windows stay hidden until React paints), and `watch_resized` (comparing outer rect between `WM_ENTERSIZEMOVE` and `WM_EXITSIZEMOVE` so window moves do not fire resize callbacks).
4. `full_screen.rs`: `is_full_screen`, `allow_full_screen`, `set_full_screen`, `watch_full_screen`, and `watch_full_screen_finished` using borderless monitor bounds (`MONITOR_DEFAULTTONEAREST` `rcMonitor`) and saved style/placement restore.
5. `state.rs`: `set_state(WindowState)` (`Minimized`, `Zoomed`, `Normal`, respecting hidden state and exiting full screen on `Normal`).
6. `pointer.rs`: `pointer`, `pointer_place`, `pointer_pressed` (`GetAsyncKeyState`), `owns_pointer` (`is_active` and `WindowFromPoint` root check), and `watch_pointer` (active-only ~16ms `SetTimer` polling cursor and button state and notifying only on change, plus activation transitions, so negative-X floating sidebar hover works without a global mouse hook).
7. `devtools.rs`: `DevToolsWindow` (`new`, `show_active_tab`, and `Drop` detaching views to `HWND_MESSAGE` + `browser.attach_to_view(None)`).
8. `key_window.rs`: `close_other_key_window` (closing standalone non-page top-level windows via `WM_CLOSE`, leaving owned bubbles and dialogs alone).

### Stage 4: Verification, CI, and docs

1. Run `bun run check`, `bun run test:ts`, `bun run test:cargo`, `bun run build`, and `bun run format` on Windows (`x86_64-pc-windows-msvc`). Confirm `wren_browser.dll` has no `vcruntime140.dll` import (`+crt-static`) and `scripts/notices.ts` collects licences for the `windows` crates cleanly.
2. Have the user smoke-test `Wren\Wren.exe` on Windows (checklist below).
3. Update `.github/workflows/ci.yml` with `windows-latest` `check` and `test` runs (installing NASM on the Windows runner if `aws-lc-sys` needs it) and update macOS-only comments.
4. Update `src/main/platform/README.md`, `AGENTS.md`, and `docs/development.md` (documenting Windows prerequisites: MSVC Build Tools, CMake, NASM) and check off completed Plan 1 items in `WINDOWS_CHECKLIST.md`.

## Verification

Automated checks on Windows (`x86_64-pc-windows-msvc`) and macOS:

- `bun run format`
- `bun run check`
- `bun run test:ts`
- `bun run test:cargo`
- `bun run build` on Windows, plus inspecting `Wren\wren_browser.dll` imports to confirm no `vcruntime140.dll` dependency

User smoke test in `Wren\Wren.exe` on Windows:

1. Launch `Wren\Wren.exe` and confirm the window opens without a blank flash, renders the UI cleanly (no dark/transparent garbage behind the web view), and shows the bundled app icon in the taskbar.
2. Open, switch, and close tabs; drag the window by its drag regions and resize from all four edges (including the top resize edge).
3. Maximize, restore, quit, and relaunch to confirm `SavedFrame` restores both normal bounds and maximized state without flashing before React paints.
4. Test second-launch URL delivery by running `Wren\Wren.exe https://example.com` while Wren is already running and confirm it routes through `openURLs`.
5. Close the last window and confirm the process exits cleanly.
