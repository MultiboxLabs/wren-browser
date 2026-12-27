# `menus/`

Native menu layer for the main menu bar, Windows popup menu, Dock/app icon menu, page context menu and UI context menus. See [src/main/README.md](../README.md) for layer rules.

## Owns

- Building `Vec<MenuItem>` lists for every menu: `main_menu/` (`mod.rs`, `submenus.rs`, `popup.rs`), `icon.rs`, `page.rs`, `item.rs`, `space.rs`, `site.rs` and `download.rs`.
- Mapping menu item IDs to platform menu icons (`mod.rs::style`, `mod.rs::icon`).
- Returning chosen item IDs to callers, or handing main-menu popup selections to `features::commands::menu_command`.

## Does not own

- Command IDs, front-window enablement (`Front`) or command dispatch, in `features/commands/`.
- Shortcut tables and key registration, in `features/shortcuts/`.
- Rendering context menus on screen, in `platform/context_menu.rs`.
- Handling IPC menu requests from pages, in `ipc/`.

## Invariants

- **Popup menu parity.** Every app item and Chromium command in the main menu must either be placed in `main_menu/popup.rs::POPUP` or explicitly justified in `LEFT_OUT` (enforced by unit tests in `main_menu/popup.rs`).

## Rules

- `menus/` never calls `ipc/` and never calls `app/` functions (`scripts/check/boundaries.ts`).
- Build every menu for every platform with no platform `#[cfg]`, so menus cannot drift between macOS and Windows.
- Menu builders only list items and hand back selections; keep feature actions in `features/`.
