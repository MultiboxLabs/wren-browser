# `features/commands/`

Main-menu and shortcut commands, front-window enablement and dispatch. See [src/main/README.md](../../README.md) for feature rules.

## Owns

- Typed command identifiers (`id.rs::FixedCommand`, `id.rs::AppCommand`) and dynamic prefixes (`space:`, `favorite:`).
- Front-window enablement (`front.rs::Front`, `is_id_allowed`, `refresh_front`, `update_front`) shared by the main menu, popup menu and shortcuts.
- Cold-launch command buffering (`mod.rs::handle_menu_command`, `replay_pending`) and dispatch (`mod.rs::menu_command`, `mod.rs::shortcut`).

## Does not own

- Building native menu trees, in `menus/main_menu/`.
- Mini Wren command overrides, in `features/windows/mini_wren/commands.rs`.
- Default key bindings and user shortcut customisations, in `features/shortcuts/`.

## Invariants

- **Command IDs are persisted data.** `id.rs::FixedCommand::id` strings are stored in `db/shortcuts.rs` and matched by `src/renderer/state/shortcuts.ts`. Never rename an existing ID; add a new variant instead (enforced by unit tests in `id.rs` and `shortcuts/commands.rs`).
- **Single dispatch entry point.** Menu bar items, shortcuts and the Windows popup menu all run through `mod.rs::menu_command` (enforced by review).
- **Stack canvas routing runs first.** `mod.rs::run` must check `canvas_step` before `MoveTabUp`/`MoveTabDown` and `SelectNextTab`/`SelectPreviousTab` when `windows::layout(state).rows` is true (enforced by review).
- **Cold-launch ordering.** `handle_menu_command` buffers non-Quit commands while `ui_profile` is unset or `pending` is non-empty so later commands cannot overtake buffered ones, and never buffers `Quit` (enforced by review).
