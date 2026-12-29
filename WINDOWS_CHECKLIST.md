# Windows Port Checklist

Tracks everything still needed to bring Wren Browser to Windows (`x86_64-pc-windows-msvc`).

> **Already done on `main` (pre-port refactors through `a338773`):** `lib.rs` `cdylib` + `wren::app_main!` entrypoint split, `+crt-static` target flag in `.cargo/config.toml`, RustCrypto migration, cross-platform scripts/manifests/notices/runtime CI action, per-platform shortcut model and Windows defaults, `platform/` capability constants and `macos_*` prefixing, Local vs Roaming `paths`, `(size, scale)` file icons, opaque `RunningApp`, Windows SQLite URI encoding and error-mapping helpers, `SavedFrame` (`maximized`) DB migration, logical DIP vs screen-pixel `PopupContent` separation, `QUITS_WITH_LAST_WINDOW` lifecycle fixes, core renderer modifier fixes, Liquid Glass CSS fallback, and cross-platform copy.

---

## Plan 1: `windows-foundation` (`Plan` mode)

Goal: bootstrap Windows development, fix Windows build/test blockers, implement the core `src/main/platform/windows/` layer with clean stubs for secondary integrations, pass `bun run check`, `bun run test:ts`, `bun run test:cargo`, and `bun run build`, boot `Wren\Wren.exe`, and enable Windows CI.

### Environment, repo hygiene & tooling fixes on Windows

- [x] Add `.gitattributes` (enforcing LF line endings, e.g. `* text=auto eol=lf`) so `core.autocrlf=true` on Windows does not break `prettier --check .` and `bun run format`
- [x] Document and verify native Windows build prerequisites (MSVC Build Tools / C compiler for bundled `rusqlite`, CMake for `aws-lc-sys` via `ureq`/`rustls`) in `docs/development.md`
- [x] Run `bun install` and `wren install` to link `.wren/runtime` on Windows
- [x] Add `/Wren/` (anchored Windows `wren bundle` output folder from `scripts/shared/platform.ts`) to `.gitignore`
- [x] Make `bun run test:cargo` prepend `.wren/runtime/runtime` to `PATH` via a small script/wrapper on Windows so test binaries find Wren Runtime's DLLs (Cargo `[env]` replaces rather than appends `PATH`)
- [x] Fix mixed path separators in `scripts/generate/strings.ts` (`catalogDir`) so `vite.config.ts`'s `file.startsWith(catalogDir)` watcher hot-reloads string edits during `bun run dev` on Windows
- [x] Verify all Windows script branches on a Windows host (`bun run test:ts`, `scripts/generate/strings.ts`, `scripts/generate/cn-tables.ts`, `scripts/check/chrome-pages.ts`, `scripts/check/compiler.ts`, `scripts/check/boundaries.ts`, `scripts/bundle/notices.ts`, `scripts/build.ts`, `scripts/dev.ts`) and fix any host-specific issues

### Cross-platform Rust & renderer bugs that block Plan 1

- [x] Fix `src/main/features/import/snapshot.rs` unit test (`glances_sqlite_db_with_uri_special_characters_in_filename`): `?` is illegal in Windows filenames; use a Windows-valid filename (`history #1 100%.sqlite`) for the live `glance()` test and keep `?` coverage in pure `immutable_uri()` tests
- [x] Fix `src/main/features/windows/open_urls.rs` unit test (`takes_the_sending_app_only_from_an_app_with_an_id`): `RunningApp::from_sender()` returns `None` on Windows (Wren Runtime reports `OpenURLsSource::Unknown`), so gate or split the test so `bun run test:cargo` passes on Windows
- [x] Fix `src/main/features/analytics/crashpad.rs` to also scan `Crashpad/reports` (where Crashpad writes `.dmp` files on Windows) alongside `pending` and `completed`
- [x] Fix `src/renderer/features/sidebar/drag/dropped-address.ts` (`fileAddress`) to convert Windows drive paths (`C:\...`) and UNC paths (`\\server\share\...`) into valid `file:///` / `file://` URLs when dropping files from File Explorer

### Crate & platform wiring

- [x] Add `[target.'cfg(target_os = "windows")'.dependencies]` (`windows` crate with required Win32 features) in `Cargo.toml`
- [x] Wire `#[cfg(target_os = "windows")] mod windows;` and `use self::windows as current;` (avoiding ambiguity with the `windows` crate) in `src/main/platform/mod.rs`, confirming `scripts/check/boundaries.ts` passes
- [x] Add `src/main/platform/windows/mod.rs` exporting capability constants:
  - `QUITS_WITH_LAST_WINDOW = true`
  - `HAS_QUIT_WARNING = false`
  - `HAS_MAIN_MENU = false`
  - `HAS_NATIVE_WINDOW_BUTTONS = false`

### Core platform modules (`paths`, `system`)

- [x] `src/main/platform/windows/paths.rs`:
  - `data_dir()` (`%LOCALAPPDATA%` / `FOLDERID_LocalAppData`)
  - `roaming_data_dir()` (`%APPDATA%` / `FOLDERID_RoamingAppData`)
  - `home_dir()` (`FOLDERID_Profile`)
  - `resources_dir()` (executable directory where `wren bundle` places `uBlock0.crx`, `wren-components`, and `LICENSES`)
- [x] `src/main/platform/windows/system.rs`:
  - `OS_NAME = "windows"`
  - `os_version()` (accurate Windows build version via `RtlGetVersion`)
  - `accent_colour()` (Windows accent colour as `#rrggbb` in sRGB)

### Core window layer (`src/main/platform/windows/window/`)

- [x] Frameless top-level Win32 `PageWindow` hosting Wren's `WebView` child `HWND` (`SetParent` / `SetWindowPos`), bundled app icon (`IDR_MAINFRAME`), and lifecycle (`open`, `show` once, `shower`, `hide`, `close`, `set_title`, `bring_forward`, `should_close`):
  - Detach/reparent Wren-owned child `HWND`s (e.g. to `HWND_MESSAGE`) before `DestroyWindow` so host destruction never prematurely destroys Runtime-owned views
  - Save and restore child keyboard focus (`GetFocus` / `SetFocus`) across `WM_ACTIVATE`
- [x] Sizing & per-monitor DPI (`WM_DPICHANGED`, `WM_GETMINMAXINFO`, `GetDpiForWindow`): `WindowSize::{Resizable, Fixed, FixedWidth}`, `content_size`, `cascade_from`, `place_as_asked`, `place_at_pointer`, `resize_from_top`, `restore_frame`, converting cleanly between logical DIPs and physical virtual-screen pixels (`RequestedBounds`, `PopupContent`)
- [x] Frameless client-area & resize edges:
  - Inset `WM_NCCALCSIZE` by `SM_CYSIZEFRAME + SM_CXPADDEDBORDER` when `IsZoomed` so maximized frameless windows aren't clipped off-screen
  - Add a transparent layered child overlay `HWND` over the top resize edge (`HTTOP` / `HTTOPLEFT` / `HTTOPRIGHT`, hidden when maximized or fullscreen) since the child `WebView` intercepts hit-testing and only answers `HTCAPTION` for drag regions
- [x] Saved frame & window state (`SavedFrame`, `frame`, `restore_saved_frame`, `set_state(WindowState)`): use `GetWindowPlacement` / `SetWindowPlacement` so maximized windows persist `rcNormalPosition` and restore maximized cleanly without showing hidden windows before React paints
- [x] Full-screen support (`is_full_screen`, `allow_full_screen`, `set_full_screen`, `watch_full_screen`, `watch_full_screen_finished`) using borderless monitor bounds and saved style/placement restore
- [x] Window kinds & appearance:
  - `WindowKind::{Window, Panel}`: Mini Wren `Panel` stays a normal top-level `WS_OVERLAPPEDWINDOW` (no `WS_EX_TOOLWINDOW` or `WS_EX_NOACTIVATE`) so it stays reachable on the taskbar and in Alt-Tab
  - `set_dark` (`DWMWA_USE_IMMERSIVE_DARK_MODE`) and Windows 11 rounded corners (`DWMWA_WINDOW_CORNER_PREFERENCE`)
  - Spike DWM backdrop (`set_backdrop(Backdrop::{Window, Panel, Sidebar})`) behind Wren's `transparent: true` `WebView` (`src/main/pages/mod.rs` / `space-background.tsx`), with a clean opaque theme-aware window background fallback if DWM backdrop is unavailable
  - `set_active`
- [x] Window state queries & event watches:
  - `is_active` (synchronous) and `watch_active` (tracking `GetActiveWindow` + owned Chromium popups/bubbles via `GW_OWNER`)
  - `watch_resized`: compare window size between `WM_ENTERSIZEMOVE` and `WM_EXITSIZEMOVE` so moves do not trigger resize callbacks
  - `watch_accent_colour`: listen to both `WM_SETTINGCHANGE` (`"ImmersiveColorSet"`) and `WM_DWMCOLORIZATIONCOLORCHANGED`
- [x] Pointer & hover tracking (`pointer`, `pointer_place`, `pointer_pressed`, `owns_pointer`, `watch_pointer`) for floating sidebar hover reveal and tab dragging
- [x] `DevToolsWindow` (`new`, `show_active_tab`) and `close_other_key_window` (closing standalone non-page windows like undocked DevTools while leaving owned bubbles/dialogs alone)

### Temporary compiling stubs (replaced in Plan 3)

- [x] Add clean stubs for `src/main/platform/windows/{apps, files, installed_apps, keyboard, secrets, shortcut, updater}.rs` returning `None` / empty / no-op so Windows compiles and boots cleanly

### Verification, CI, and docs

- [x] Pass `bun run check`, `bun run test:ts`, `bun run test:cargo`, and `bun run build` on Windows (`x86_64-pc-windows-msvc`), confirming release DLL has no unexpected `vcruntime140.dll` dependency (`+crt-static`)
- [x] Smoke-test `Wren\Wren.exe` on Windows: window opens, renders UI, opens/switches tabs, handles second-launch URL delivery (`openURLs`), and quits cleanly on last window close
- [x] Add `windows-latest` `check` and `test` jobs to `.github/workflows/ci.yml` (and update macOS-only comments in `ci.yml`)
- [x] Update `src/main/platform/README.md` (and `AGENTS.md` / `docs/development.md` where needed) for Windows

---

## Plan 2: `windows-chrome` (`Iterative` mode)

Goal: build the Windows-specific UI surfaces (Window Control buttons and menu bar replacement) and tune Win32 window feel, layout, and styling round by round in `Wren.exe`.

### Window Control buttons & window-state IPC

- [x] Finalise Window Control button placement across all four window types:
  - Main browser window (top address bar vs sidebar address bar, sidebar open vs collapsed)
  - Mini Wren (coordinating with top-right `OpenButton`)
  - Settings window (fixed width on macOS; `WindowSize::Resizable` with Maximize/Restore & Snap Layouts on Windows/other platforms, coordinating with top-right `PaneToolbar`)
  - Onboarding window (`WindowSize::Fixed` — non-maximizable variant)
- [x] Expose `window.close` IPC on Settings and Onboarding windows (`handle_page` / `PageRef` in `src/main/ipc/window.rs`), not only browser/Mini Wren windows
- [x] Add cross-platform maximized-state observation (`is_maximized` / `watch_maximized` on `PageWindow`, `false` / no-op on macOS) plus minimize, maximize/restore, and maximized-state IPC in `src/main/ipc/window.rs` and `src/renderer/ipc/client.ts`
- [x] Add Windows 11 Snap Layouts hover support for the maximize button (`windows_set_maximize_button_rect` + layered `HTMAXBUTTON` overlay `HWND` and hover state)
- [x] Optional: add `windows_show_system_menu` for title bar right-click / `Alt+Space` native Win32 system menu (`GetSystemMenu`)
- [x] Implement the Window Control buttons component (maximizable and non-maximizable variants) in `src/renderer/` and wire it into main window, Mini Wren, Settings, and Onboarding

### Menu bar replacement, fullscreen/quit commands & Jump List (`HAS_MAIN_MENU = false`)

- [x] Add a Windows window-fullscreen toggle action (`F11` shortcut + command/IPC) and Quit action/shortcut (since macOS relies on `MenuRole::ToggleFullScreen` and `MenuRole::Quit` in `main_menu.rs`)
- [x] Design and implement the Windows app menu UI (keeping `menus/main_menu/` building the logical menu as the source of truth for `shortcuts::set_list`)
- [x] Make an explicit disposition (in app menu, elsewhere in UI, or omitted) for every action in `src/main/menus/main_menu/` and preserve blocked-window / onboarding enabled-state rules:
  - App: About, Settings, Import (`wren://migrate`), Set as Default Browser, Check for Updates (disabled/hidden while updater is deferred), Quit
  - File: New Window, New Incognito Window, New Mini Wren, New Tab, Open Command Bar, Open as Tab, New Split Tab, Close Tab, Close Window, Reopen Closed Tab, Save Page, QR Code, Print, Print Using System Dialog
  - Edit: Copy URL, Find / Find Next / Find Previous
  - View: Toggle Sidebar, Toggle Address Bar, Reload, Force Reload, Stop, Page Zoom (Actual Size / Zoom In / Zoom Out), Cast, Developer Tools, JavaScript Console, Inspect Elements, View Source, Toggle Full Screen
  - Spaces, History (Back, Forward, Home, History, Clear Browsing Data), Tab (Select Next/Previous, Duplicate, Mute Site, Group Tab, Move Tab Up/Down, Close Other Tabs, Close Tabs Below), Window (Downloads, Extensions, Password Manager, Task Manager), and Debug-only Development menu (Toggle UI DevTools, Reload UI, Open Peek Tab, Reset Onboarding)
- [x] Handle Updates controls in Settings (`src/renderer/pages/settings/panes/updates.tsx`) while the Windows updater is deferred (`status === null`: decide whether to hide or disable Update Channel and Automatic Updates controls)
- [x] Fix cold-launch taskbar Jump List race (`Wren_SetDockMenu` firing `on_menu_command` right after `on_ready` before async `ui_profile` finishes in `src/main/app/callbacks.rs`), and verify Jump List works when running, during onboarding, and from a cold start
- [x] Decide default-browser UX before the Windows installer exists: keep Onboarding (`makeBodyWindows`), Library card, and Settings wired as-is; defer `.html`/Default Apps registry verification to the Windows installer work

### Windows shortcuts UI, visual & interaction polish

- [x] Widen `ShortcutField` (`src/renderer/pages/settings/panes/shortcuts/shortcut-field.tsx` uses `--settings-shortcut-width`: `72px` macOS / `132px` Windows, fitting `Ctrl+Shift+I` and `Alt+Shift+Down`)
- [x] Fix `keyOfCode` in `src/renderer/utils/shortcut.ts` so Windows shortcut recording matches Wren Runtime's US-layout physical key mapping (`WrenKeyboard.h`) rather than applying `getLayoutMap()` on non-US Windows layouts
- [x] Define `--window-corner` for Windows in `src/renderer/index.css` (rounded on Windows 11 when restored; generalize `[data-full-screen]` and add `[data-maximized]` -> `0px` outside macOS too)
- [x] Replace or adapt hardcoded macOS traffic-light circles in `src/renderer/pages/settings/panes/window-preview.tsx` and audit unnecessary top-left traffic-light clearance in `src/renderer/features/library/library.tsx` and `src/renderer/pages/settings/frame.tsx` when `hasNativeWindowButtons()` is false
- [x] Tune backdrop / space background and `:root:not([data-glass])` CSS fallback in light & dark mode, active & inactive windows (`WS_EX_NOREDIRECTIONBITMAP` + `DWMWA_SYSTEMBACKDROP_TYPE` without `-1` extended frame margins preserves real Mica/Acrylic while eliminating DWM ghost caption buttons; WinUI 3 Fluent palette in `src/renderer/components/ui/fluent.css` and Settings/Menu/Switch variants)
- [x] Audit Windows typography (`Segoe UI` weights/sizing/smoothing), scrollbars, `.drag` / `.no-drag` regions (including title bar double-click to maximize), and DPI scaling (`100%`, `125%`, `150%`, `200%`, mixed-DPI multi-monitor)
- [x] Review macOS-only acknowledgements and copy (`src/renderer/pages/settings/links.ts` Sparkle hidden on Windows, `src/strings/en/onboarding.json` `makeBodyWindows`, and `HAS_QUIT_WARNING = false` hiding macOS `(⌘Q)` row)

---

## Plan 3: `windows-integrations` (`Plan` mode)

Goal: replace every Plan 1 stub (except `updater.rs`) with full native Windows implementations and Windows browser import.

### Window, input, and file integrations

- [x] `src/main/platform/windows/apps.rs`: implement `RunningApp` holding foreground `HWND` (`frontmost_other_app` via `GetForegroundWindow`, process/window display name, `activate()` restoring and focusing the window, `from_sender()` returning `None`)
- [x] `src/main/platform/windows/shortcut.rs`: implement `GlobalShortcut` via `RegisterHotKey` / `UnregisterHotKey` + `WM_HOTKEY` dispatch for global Mini Wren (`Alt+Shift+N` default), respecting the active keyboard layout and returning `None` when already taken
- [x] `src/main/platform/windows/keyboard.rs`: implement `KeyWatch` to intercept `Ctrl+Tab`, `Ctrl+Shift+Tab` (with repeat), `Escape`, and `Ctrl` release before Chromium or pages see them
- [x] `src/main/platform/windows/files.rs` (including a Windows PNG encoder via WIC or a lightweight crate):
  - `file_thumbnail(path, size, scale, done)` via `IShellItemImageFactory::GetImage` on a worker thread, posting PNG bytes back to the main thread
  - `file_type_icon(name, size, scale)` at full requested pixel size (`40pt × 2 = 80px`, `112pt × 2 = 224px` — use `SHGetImageList(SHIL_JUMBO)` or `IShellItemImageFactory`, not 32px-capped `SHGFI_ICON`)
  - `file_kind(name)` via `SHGetFileInfoW` (`SHGFI_USEFILEATTRIBUTES | SHGFI_TYPENAME`)

### Browser import on Windows

- [x] Fix `Snapshot::drop` in `src/main/features/import/snapshot.rs`: drop `db: Connection` _before_ `fs::remove_dir_all(&self.folder)` so Windows does not fail with `ERROR_SHARING_VIOLATION` and leak `%TEMP%\wren-import-*` copies
- [x] Design locked-database and unreadable-profile handling for Windows in `src/main/features/import/source.rs`, `src/main/features/import/listing.rs`, and `src/strings/en/import.json` (open Chromium browsers lock `Cookies`/`History` on Windows; surface a clear "close the browser and retry" message instead of silently dropping browsers or showing raw OS errors / macOS Full Disk Access prompts)
- [x] Gate macOS `1024 / 824` squircle icon padding compensation in `src/renderer/features/migrate/source-icon.tsx` to macOS so Windows browser icons are not scaled up ~1.24x
- [x] Add `aes-gcm` dependency in `Cargo.toml` matching the existing `aes 0.9` / `cipher 0.5` versions in `Cargo.lock`
- [x] `src/main/platform/windows/installed_apps.rs`: implement `is_app_installed(id)` and `installed_app_icon(id, size, scale)` (App Paths registry / known install paths / MSIX package lookup + high-res icon extraction to PNG)
- [x] `src/main/platform/windows/secrets.rs`: read Chromium `Local State` `os_crypt.encrypted_key`, unwrap via DPAPI (`CryptUnprotectData`), and decrypt `v10` AES-256-GCM cookies (returning `None` cleanly for undecryptable / `v20` App-Bound Encrypted cookies so left-out counts report accurately)
- [x] Refactor `src/main/features/import/sources.rs` into per-OS source definitions with Windows app IDs and Local/Roaming data paths:
  - Local (`%LOCALAPPDATA%`): Chrome (`Google/Chrome/User Data`), Edge (`Microsoft/Edge/User Data`), Brave (`BraveSoftware/Brave-Browser/User Data`), Vivaldi (`Vivaldi/User Data`), Helium, Arc (MSIX package path), Dia (if available on Windows)
  - Roaming (`%APPDATA%`): Firefox (`Mozilla/Firefox`), Zen (`zen`), Opera (`Opera Software/Opera Stable`)
- [ ] Audit browser-specific import adapters for Windows (`src/main/features/import/browsers/arc.rs` machine-ID fallback updated for Windows; `src/main/features/import/browsers/dia/mod.rs` open-folder state safely returns empty, but Windows `tabs.db` key derivation and live Windows Arc/Dia layouts are still unverified against real installs)
- [x] Verify live browser import on Windows (verified on Edge in `Wren\Wren.exe`, with `v20` cookies reported in left-out count)

---

## Not planned right now

Items deferred until after Plans 1–3 deliver a complete local Windows browser.

### Automated E2E & performance testing on Windows

- [ ] Fix hardcoded `metaKey` in `src/renderer/e2e/dragging.ts` so `sidebar-drags` multi-select scenarios dispatch `ctrlKey` on Windows
- [ ] Port `scripts/run/usage.ts` process CPU/RSS sampling off Unix `ps -axww` so `bun run test:perf` works on Windows
- [ ] Fix Windows `launchApp` / `stopApp` in `scripts/run/launch.ts`: honour `background` and `newInstance` semantics for `scripts/run/page-run.ts`, and scope `stopApp` to the test bundle process rather than `taskkill /IM Wren.exe` (which would kill a user's installed Wren)
- [ ] Run and fix any remaining Windows issues across all 7 scenarios in `bun run test:e2e` (`sidebar-drags`, `peeks`, `spaces`, `omnibox-find`, `downloads`, `window`, `layouts`) and `bun run test:perf`

### Windows auto-updater (`src/main/platform/windows/updater/`, `.agent/plans/completed/windows-updater.md`)

- [x] Choose a Windows update mechanism: Velopack, pinned in `Cargo.toml` and packed by `scripts/bundle/velopack.ts`
- [x] Implement `Updater` (`start`, `state`, `set_options`, `check`, `download`, `install_as_app_quits`) supporting stable and beta channels plus About page status
- [x] Add the chosen updater's licence to `scripts/bundle/notices.ts` and Settings Acknowledgements (the `velopack` crate's, through `crates()`, which `Update.exe` shares)

### Installer, code signing, and release publishing

- [x] Support a sign command for Windows cloud signing (e.g., Azure Trusted Signing) alongside `--identity`: `WREN_WINDOWS_SIGN_COMMAND` goes to `wren bundle --sign-command` in `scripts/build.ts` and to `vpk`'s sign template in `scripts/bundle/velopack.ts`, and names its own timestamp server
- [x] Choose and build a Windows installer (Inno Setup / NSIS / MSIX / Velopack), registering `http`, `https`, and `.html` Default Apps / `ProgID` associations (verifying Windows Default Apps selection and `.html` file launch delivering a URL to `openURLs`), and granting the documented Chromium sandbox read ACLs when installing outside `Program Files` / user-owned bundle folders (otherwise the network service runs unsandboxed)
- [ ] Set up Authenticode code signing for `Wren.exe`, `wren_browser.dll`, runtime DLLs, and installer
- [x] Extend `scripts/publish.ts` (and release feed/deltas if applicable) to build, sign, package, and publish Windows releases alongside macOS (`scripts/publish/windows.ts`; the site's Windows feeds are still to build)
- [x] Update `.github/ISSUE_TEMPLATE/bug_report.yml` (asks for the macOS or Windows version, and points Windows crash reports to Event Viewer), `scripts/generate/sync-ublock.ts` (unzips with its own `extractZip`), and `docs/publishing.md` for Windows
- [x] Update `README.md` for Windows once a Windows release can be downloaded

### Known Windows platform limitations & product notes

- **Chrome `v20` App-Bound Encryption cookies:** Not decryptable by unprivileged third-party browsers; handled gracefully via the import summary's left-out count.
- **External-link sender detection:** Wren Runtime reports `OpenURLsSource::Unknown` for external URLs on Windows, so Mini Wren's return-to-previous-app works for global-shortcut Mini Wrens (`frontmost_other_app()`), not links clicked in other apps.
- **Global Mini Wren (`Alt+Shift+N`) with `QUITS_WITH_LAST_WINDOW = true`:** Only fires while at least one Wren window is open (unless a background/tray mode is designed later).
