# `commands/`

A part. It owns Wren's main-menu and shortcut commands, their typed IDs, front-window enablement and dispatch. [The main process](../../README.md) says where code goes.

## Owns

- Typed command IDs (`FixedCommand`, `AppCommand`) and dynamic prefixes (`space:`, `favorite:`).
- Front-window enablement (`Front`, `is_id_allowed`) used by both menus and shortcuts.
- Cold-launch command buffering and dispatch from `App::menu_command`, `App::shortcut` and the popup main menu.

## Does not own

- Listing menu items and submenus, in `menus/main_menu/`.
- Mini Wren's command overrides, in `windows/mini_wren/commands.rs`.
- Default key bindings and user shortcut overrides, in `shortcuts/`.

## Invariants

- **Command IDs are stored data.** `FixedCommand::id` values are persisted in `db/shortcuts.rs` and matched by `src/renderer/state/shortcuts.ts`. Never rename an existing ID; add a new variant instead.
- **One entry point for main-menu commands.** Menu bar items, shortcuts and the Windows popup menu all dispatch through `commands::menu_command`.
