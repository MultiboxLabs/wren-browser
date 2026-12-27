# `features/shortcuts/`

Keyboard shortcuts, user customisations and Wren Runtime's active shortcut list. See [src/main/README.md](../../README.md) for feature rules.

## Owns

- Default shortcut table and per-command priority over site keys (`commands.rs`, `rows.rs`).
- Recording, validating and resetting user shortcut overrides (`mod.rs::record`, `mod.rs::restore_default`, `keys.rs`).
- Building and installing Wren Runtime's shortcut list (`list.rs::build`, `mod.rs::set_list`) and deciding which events pass on to web pages (`mod.rs::passes_on`).

## Does not own

- Storing user shortcut overrides on disk, in `db/shortcuts.rs`.
- Command IDs and dispatch, in `features/commands/`.
- Native menu descriptors, in `menus/main_menu/`.
- Shortcuts settings UI and IPC calls, in `src/renderer/pages/settings/` and `ipc/shortcuts.rs`.

## Invariants

- **No duplicate or reserved keys in the active shortcut list.** Wren Runtime rejects the entire shortcut list if two commands claim the same key at the same time, disabling every shortcut. `mod.rs::owner` and `list.rs::build` prevent collisions and reserved keys (enforced by unit tests in `shortcuts/list.rs` and `shortcuts/commands.rs`).
- **Command IDs stay stable.** Custom shortcuts are keyed on disk by `FixedCommand::id` and matched by `src/renderer/state/shortcuts.ts`. Never rename an existing ID; add a new ID for a new command (enforced by unit tests in `shortcuts/commands.rs` and `commands/id.rs`).
