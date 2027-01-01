# `features/settings/`

Persisted user settings, default-browser status and the Settings window. See [src/main/README.md](../../README.md) for feature rules.

## Owns

- The single write path for persisted settings (`mod.rs::{update, update_from_onboarding}`), applying side effects (updater, profiles, layouts, extensions) and broadcasting changes (`ipc::broadcast_settings`).
- The Settings `PageWindow` (`window.rs::show`, `window.rs::current`), stored in `SettingsState`.
- Checking and caching default-browser state (`mod.rs::check_default_browser`, `mod.rs::default_browser`), and whether the user can still choose it (`mod.rs::can_set_default_browser`).
- Opening external and `chrome://` links from Settings (`mod.rs::open_link`).

## Does not own

- Reading and writing settings on disk, in `db/settings.rs`.
- Warn Before Quitting, owned by `features/quit_warning.rs` (kept in macOS defaults, not `db/settings.rs`).
- Settings IPC calls and page UI, in `ipc/settings.rs` and `src/renderer/pages/settings/`.

## Invariants

- **Single settings write path.** Every persisted setting change (from the Settings page, menu items such as `toggle_address_bar`, onboarding or Chromium autofill callbacks) goes through `mod.rs::update` or `mod.rs::update_from_onboarding` (both wrap private `apply_update`) so saving, side effects and `ipc::broadcast_settings` never drift (enforced by `scripts/check/boundaries.ts`).
- **At most one Settings window.** `window.rs::show` focuses the existing Settings `PageWindow` if one is already open (enforced by `SettingsState`).
- **Broadcast reaches every window.** `ipc::broadcast_settings` updates both the Settings window and every browser window so menu-driven toggles show immediately in Settings (enforced by review).
