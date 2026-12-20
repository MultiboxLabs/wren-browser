# Windows integrations

## Progress and current state

- **Status:** `in progress`
- **Commits so far:** `5774cae` (Stage 1), `3e9d363` (Stage 2), Stage 3 (`installed_apps.rs`, `secrets.rs`, `aes-gcm`)
- **Next step:** implement Stage 4 (`snapshot.rs`, `sources.rs`, `source.rs`, `listing.rs`, `arc.rs`, `dia/mod.rs`, migrate UI, `WINDOWS_CHECKLIST.md`), offer structure review, run checks/build, and commit.

## Goal and non-goals

Today on Windows, six modules in `src/main/platform/windows/` (`apps.rs`, `shortcut.rs`, `keyboard.rs`, `files.rs`, `installed_apps.rs`, `secrets.rs`) are Plan 1 stubs returning `None` / empty / no-op, `src/main/import/sources.rs` lists only macOS paths and bundle IDs, `Snapshot::drop` leaks temp directories on Windows, and locked Chromium databases fail with raw OS errors or vanish from surveys.

This plan replaces all six stubs with native Windows implementations and delivers full Windows browser import (discovery, icons, DPAPI + AES-256-GCM `v10` cookies, locked-browser UX, and per-OS sources).

**Non-goals:** Windows auto-updater (`updater.rs`), E2E/perf scripts on Windows, Windows installer, code signing, publishing, and decrypting Chrome `v20` App-Bound Encrypted cookies (which return `None` cleanly so left-out counts stay accurate).

## Read first

- [AGENTS.md](../../AGENTS.md) and [.agent/workflow.md](../workflow.md)
- [src/main/README.md](../../src/main/README.md), [src/main/platform/README.md](../../src/main/platform/README.md), [src/main/import/README.md](../../src/main/import/README.md), [src/renderer/README.md](../../src/renderer/README.md)
- Stubs: `src/main/platform/windows/{apps,shortcut,keyboard,files,installed_apps,secrets}.rs`
- Reference implementations: `src/main/platform/macos/{apps,keyboard,files,installed_apps,secrets}.rs` and `src/main/platform/macos/shortcut/{mod,layout}.rs`
- Import & UI: `src/main/import/{snapshot,source,sources,listing,run}.rs`, `src/main/import/browsers/{arc.rs,dia/mod.rs}`, `src/main/import/engines/chromium/{mod,cookies}.rs`, `src/renderer/ipc/migrate.ts`, `src/renderer/state/migrate.ts`, `src/renderer/components/migrate/source-icon.tsx`, `src/renderer/pages/migrate/migrate.tsx`, `src/renderer/pages/onboarding/steps/bring.tsx`

## Decisions

1. **AES-256-GCM for Windows cookies (`platform/windows/secrets.rs`).**
   - _Recommendation:_ add `aes-gcm = "0.11"` under `[target.'cfg(target_os = "windows")'.dependencies]` in `Cargo.toml` (matches `aes 0.9` / `cipher 0.5` in `Cargo.lock`, mirrors `sha1` under macOS dependencies, pure Rust, zero unsafe crypto FFI, scoped to `platform/windows/` by `scripts/check-boundaries.ts`). No `base64` or `png` crate is needed: `secrets.rs` decodes base64 in ~25 lines and `files.rs` encodes PNGs via WIC.
   - _Alternative:_ use Win32 CNG (`BCryptDecrypt` via `windows`'s `Win32_Security_Cryptography`) to avoid adding a crate, at the cost of verbose unsafe FFI.
2. **Locked Chromium databases while a source browser is open on Windows.**
   - _Recommendation:_ add `ReadError::InUse` (for Windows sharing/lock errors 32/33 and locked SQLite `CannotOpen`), expose `access: "browserOpen"` alongside `"fullDiskAccess"` in `ListedSource` / `ListedSurvey`, and show a calm banner with a **Try Again** button in `wren://migrate` and onboarding `Bring` while still letting unlocked items (bookmarks, extensions) be imported. If a run hits a locked file, show `"Close {source} and try again."` instead of raw `os error 32`.
   - _Alternative:_ block starting an import whenever any database of the chosen browser is locked.
3. **Windows browser list in `src/main/import/sources.rs`.**
   - _Recommendation:_ list Chrome, Edge, Brave, Vivaldi, Opera, Firefox, Zen, Helium, Arc (MSIX + fallback path), and Dia (MSIX + fallback path) on Windows, omitting Safari. Note that Dia's Windows `tabs.db` key derivation cannot be verified without a live Windows Dia install and will be reported as unverified.
   - _Alternative:_ omit Dia on Windows until tested against a live Windows Dia install.

## Where it lands

- **No new `State` fields, no new main-process files, and no new cross-folder calls.**
- `src/main/platform/windows/{apps,shortcut,keyboard,files,installed_apps,secrets}.rs`: fill existing platform implementations (`src/main/platform/README.md`). Shared WIC PNG helpers live as `pub(super)` functions in `platform/windows/files.rs` for `installed_apps.rs`, mirroring `macos/files.rs`. `installed_apps.rs` names no browsers (`src/main/import/README.md`): it resolves generic Windows app IDs (`<name>.exe` via `App Paths`, `StartMenuInternet`, `Uninstall`; `package:<prefix>` via `AppModel\Repository\Packages`).
- `src/main/platform/keyboard.rs`: remove `#[cfg_attr(target_os = "windows", expect(dead_code, ...))]` on `Key` once Windows constructs `Key`.
- `Cargo.toml`: add `Win32_Security_Cryptography` to `windows` features and (per Decision 1) `aes-gcm = "0.11"` under `[target.'cfg(target_os = "windows")'.dependencies]`.
- `src/main/import/snapshot.rs`: drop `Connection` before removing the temp folder (declare `db` before a `TempFolder` guard field so Rust drops `db` first).
- `src/main/import/sources.rs`: select per-OS `SOURCES` via `cfg!(target_os = "macos")` (`src/main/README.md`, "Code for one platform" rule 2: both definitions compile everywhere and unit tests cover both; no `#[cfg(...)]` outside `platform/`).
- `src/main/import/{source,listing}.rs` and `src/renderer/ipc/migrate.ts`: extend `access` union on `ListedSource` / `ListedSurvey` to `"fullDiskAccess" | "browserOpen"` on both sides in one commit (`AGENTS.md`, `src/main/ipc/README.md`).
- `src/renderer/components/migrate/source-icon.tsx`: gate `824 / 1024` scaling with `isMac()` from `@/utils/platform` (`src/renderer/README.md`).
- `src/strings/en/{import,onboarding}.json`: add `"browserOpen"` notice, retry button, and `inUse` read-error strings, read by full path.

## Stages

### Stage 1: Window and input integrations (`apps.rs`, `shortcut.rs`, `keyboard.rs`)

- `apps.rs`: `RunningApp` stores foreground `HWND` + display name (executable stem via `QueryFullProcessImageNameW`, falling back to `GetWindowTextW`); `frontmost_other_app` filters out Wren's PID; `activate` restores iconic windows (`SW_RESTORE`) and calls `SetForegroundWindow`; `from_sender` stays `None`.
- `shortcut.rs`: `GlobalShortcut` creates a hidden `HWND_MESSAGE` dispatcher window on the main thread, maps `ShortcutModifiers` (`PRIMARY | CONTROL` -> `MOD_CONTROL`, `SHIFT`, `ALT`, plus `MOD_NOREPEAT`) and active-layout letter via `VkKeyScanExW` (falling back to `'A'..='Z'`), registers via `RegisterHotKey` (returning `None` if taken), and unregisters on `Drop`.
- `keyboard.rs`: `KeyWatch` installs a main-thread `WH_KEYBOARD` hook (`GetCurrentThreadId()`), intercepts `Ctrl+Tab` / `Ctrl+Shift+Tab` (with repeat, excluding Alt/Win) and `Escape` when `take(key)` returns `true`, emits `ControlUp` on `VK_CONTROL` key-up without consuming it, and unhooks on `Drop`. Remove Windows `expect(dead_code)` in `platform/keyboard.rs`.
- Commit: `feat: implement Windows apps, global shortcut and tab switcher keys`.

### Stage 2: File thumbnails, type icons and kinds (`files.rs`)

- Add WIC PNG encoder helpers (`HBITMAP` / `HICON` -> PNG, handling non-alpha 32bpp DIBs and `SHIL_JUMBO` top-left padding crops) using `IWICImagingFactory` + `SHCreateMemStream`.
- `file_thumbnail`: spawn worker thread with STA COM (`CoInitializeEx`), call `IShellItemImageFactory::GetImage(..., SIIGBF_RESIZETOFIT)`, encode PNG, post back via `MainOnce` + `wren::post_to_main_thread`.
- `file_type_icon`: resolve system icon index via `SHGetFileInfoW(SHGFI_USEFILEATTRIBUTES | SHGFI_SYSICONINDEX)`, fetch from `SHGetImageList` (`SHIL_JUMBO` / `SHIL_EXTRALARGE` / `SHIL_LARGE` / `SHIL_SMALL`), scale via WIC to `(size * scale)` px.
- `file_kind`: query `SHGetFileInfoW(SHGFI_USEFILEATTRIBUTES | SHGFI_TYPENAME)` when `name` has an extension.
- Unit tests for `file_kind`, `file_type_icon` PNG dimensions (`80x80`, `224x224`), and `file_thumbnail` on a temp image.
- Commit: `feat: implement Windows file thumbnails, icons and kinds`.

### Stage 3: Installed browser discovery and cookie decryption (`installed_apps.rs`, `secrets.rs`)

- `installed_apps.rs`: resolve `<exe>` through `App Paths` (HKCU/HKLM), `StartMenuInternet`, and `Uninstall`, and `package:<prefix>` through `AppModel\Repository\Packages` (`AppxManifest.xml` logo assets). Extract high-res PNG icons (`IShellItemImageFactory` on executables, manifest PNG scaling for MSIX) via `files.rs` WIC helpers.
- `secrets.rs`: read `Local State` `os_crypt.encrypted_key`, base64-decode, verify & strip `DPAPI` prefix, unwrap via `CryptUnprotectData` (+ `LocalFree`), cache by `data_folder`, and decrypt `v10` AES-256-GCM cookies (12-byte nonce + ciphertext + 16-byte tag), returning `None` cleanly for `v20` or malformed values.
- Unit tests for base64, DPAPI round-trip, `v10` encrypt/decrypt, `v20` fallback, and installed-app icon lookup.
- Commit: `feat: implement Windows installed app lookup and cookie decryption`.

### Stage 4: Windows browser import, snapshot fix and locked-database UX

- Fix `Snapshot::drop` in `src/main/import/snapshot.rs` so `db` drops before temp-dir removal, with a unit test asserting cleanup.
- Refactor `src/main/import/sources.rs` into per-OS source definitions (supporting fallback folders for MSIX browsers) and add unit tests covering both OS lists.
- Audit `src/main/import/browsers/arc.rs` (deterministic `machineID` fallback preferring locally present profile directories when `macos_app_preferences` is `None`) and `src/main/import/browsers/dia/mod.rs` (closed-folder fallback).
- Wire `ReadError::InUse` and `"browserOpen"` notice + **Try Again** UI across `import/`, `ipc/migrate.ts`, `state/migrate.ts`, `migrate.tsx`, `bring.tsx`, and `src/strings/en/{import,onboarding}.json`.
- Gate macOS `824 / 1024` scaling in `src/renderer/components/migrate/source-icon.tsx` behind `isMac()`.
- Check off Plan 3 items in `WINDOWS_CHECKLIST.md`.
- Commit: `feat: enable Windows browser import and handle locked databases`.

## Verification

- **Windows (`x86_64-pc-windows-msvc`):** after each stage run `bun run check`, `bun run test:cargo`, `bun run test:ts` (Stage 4), and `bun run format`; after Stage 4 run `bun run build` and check `Wren\Wren.exe` release DLL imports.
- **macOS:** every Rust file outside `platform/windows/` compiles on macOS; verify on macOS (or CI's macOS job after push) that macOS `check` and `test:cargo` remain green.
- **Second reader:** offer a structure review (`.agents/skills/structure-review/SKILL.md`) before committing Stage 4 (which touches `import/`, `ipc/` shapes, and `sources.rs`).
- **Live checks for the user in `Wren\Wren.exe` (ask before launching):**
  1. Press `Alt+Shift+N` from another app -> Mini Wren opens; close it -> previous app returns to front.
  2. Hold `Ctrl+Tab` / `Ctrl+Shift+Tab` in a multi-tab window -> tab switcher opens, steps on repeat, commits on `Ctrl` release, cancels on `Escape`.
  3. Download an image and a PDF -> downloads shelf & Library show crisp thumbnails, file-type icons, and file kinds.
  4. Open `wren://migrate` with Chrome/Edge **open** -> browser icons render at natural size (not 1.24x), `"browserOpen"` notice appears for locked databases with **Try Again**; close Chrome/Edge -> **Try Again** reveals full counts and import completes cleanly (reporting `v20` cookies in left-out count if present, leaving no `%TEMP%\wren-import-*` folders).
