# `platform/`

OS abstraction layer for everything that differs between macOS and Windows. See [src/main/README.md](../README.md) for layer rules.

## Owns

- Cross-platform interface files at `platform/*.rs` (`window.rs`, `context_menu.rs`, `dialog.rs`, `files.rs`, `secrets.rs`, `updater.rs`, `system.rs`, `paths.rs`, `keyboard.rs`, `shortcut.rs`, `apps.rs`, `installed_apps.rs`, `property_list.rs`).
- Per-OS implementations in `platform/macos/` and `platform/windows/` mirroring the same filenames. Where one OS replaces Wren Runtime's implementation (such as Windows context menus), the other OS's file delegates to Wren Runtime.

## Does not own

- Cross-platform Wren Runtime calls. Those belong in `features/`.
- Application behaviour or anything requiring `State`. Callers pass values and callbacks in.

## Invariants

- **Platform crates stay in their OS folder.** `objc2`/AppKit stay in `platform/macos/`; `windows`/`windows_sys`/Velopack stay in `platform/windows/` (enforced by `scripts/check/boundaries.ts` from `Cargo.toml`).
- **Interface files have no platform `#[cfg]`.** Only `platform/mod.rs` selects `macos` or `windows` as `current`, so every machine compiles every interface signature (enforced by `scripts/check/boundaries.ts`; the sole allowed attribute is `#[cfg_attr(target_os = ..., expect(dead_code, reason = ...))]` for in-progress port gaps).

## Rules

- `platform/` calls no features and no other layers (`scripts/check/boundaries.ts`).
- Name cross-platform capabilities for what they do, not in one OS's terms (`secrets`, not `keychain`).
- Prefix single-OS hooks with the OS name (`macos_set_buttons`, `windows_show_system_menu`) so readers know they are no-ops elsewhere; rename once a second OS implements them.
- Return an honest answer (`None`, `Unsupported` or a `HAS_*` constant) when an OS lacks a capability; never report fabricated state.
