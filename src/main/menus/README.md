# `menus/`

Native menu layer for the main menu bar, Windows popup menu, Dock/app icon menu, page context menu and UI context menus. See [src/main/README.md](../README.md) for layer rules.

## Owns

- Pure `Vec<MenuItem>` descriptor construction and native menu bar application (`main_menu/mod.rs::{main_menu, onboarding_menu, apply, update_front, set_default_browser_item}`, `main_menu/submenus.rs`, `main_menu/popup.rs`), plus `icon.rs`, `page.rs`, `item.rs`, `space.rs`, `site.rs` and `download.rs`.
- Mapping menu item IDs to platform menu icons (`mod.rs::style`, `mod.rs::icon`).
- Returning chosen item IDs to callers, or handing main-menu popup selections to `features::commands::menu_command`.

## Does not own

- Command IDs, front-window enablement (`Front`), main-menu/shortcut orchestration (`update_main_menu`, `update_front_menu`) or command dispatch, in `features/commands/`.
- Shortcut tables and key registration, in `features/shortcuts/`.
- Rendering context menus on screen, in `platform/context_menu.rs`.
- Handling IPC menu requests from pages, in `ipc/`.

## Invariants

- **Popup menu parity.** Every app item and Chromium command in the main menu must either be placed in `main_menu/popup.rs::POPUP` or explicitly justified in `LEFT_OUT` (enforced by unit tests in `main_menu/popup.rs`).
- **Front-update parity.** `main_menu/mod.rs::front_items` builds only browser submenus (never app-menu items with placeholder arguments) and matches every front-acting item of `main_menu` (enforced by unit tests in `main_menu/mod.rs`).
- **Distinct icon-mapped IDs.** Menus that share `mod.rs::icon` must not reuse another menu's item ID with a different meaning (for example `download::REMOVE` is `"remove-download"`, distinct from `item::REMOVE`; enforced by unit tests in `mod.rs`).

## Rules

- `menus/` never calls `ipc/` and never calls `app/` functions (`scripts/check/boundaries.ts`).
- Build every menu for every platform with no platform `#[cfg]`, so menus cannot drift between macOS and Windows.
- Menu builders only list items and hand back selections; keep feature actions and orchestration in `features/`.
