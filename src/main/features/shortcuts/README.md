# `features/shortcuts/`

Keyboard shortcuts, user customisations and Wren Runtime's active shortcut list. See [src/main/README.md](../../README.md) for feature rules.

## Owns

- Default shortcut table using typed `FixedCommand` / `ChromiumCommand` / `SwitcherStep` actions (`commands.rs`, `rows.rs`).
- Recording, validating and resetting user shortcut overrides (`mod.rs::record`, `mod.rs::restore_default`, `keys.rs`).
- Building, installing and clearing Wren Runtime's shortcut list (`list.rs::build`, `mod.rs::set_list`, `mod.rs::clear_list`) and deciding which events pass on to web pages (`mod.rs::passes_on`).

## Does not own

- Storing user shortcut overrides on disk, in `db/shortcuts.rs`.
- Command IDs, front-window gating, main-menu orchestration and dispatch, in `features/commands/`.
- Native menu descriptors, in `menus/main_menu/`.
- Shortcuts settings UI and IPC calls, in `src/renderer/pages/settings/` and `ipc/shortcuts.rs`.

## Invariants

- **No duplicate or reserved keys in the active shortcut list.** Wren Runtime rejects the entire shortcut list if two commands claim the same key at the same time, disabling every shortcut. `rows::holder` (including active `also` fallback keys while a command keeps its default), `keys::is_reserved` (including `F11` and `Alt+F4` on Windows and `Ctrl+Cmd+F` on macOS) and `list.rs::build` prevent collisions and reserved keys (enforced by unit tests in `keys.rs`, `rows.rs`, `list.rs` and `mod.rs`).
- **No browser shortcuts during onboarding.** `commands::update_main_menu` calls `clear_list` while onboarding is open so browser shortcuts do not register before setup finishes.
- **Global Mini Wren hotkey follows resolved state.** `mod.rs::save` refreshes `windows::mini_wren::take_key` whenever New Mini Wren's resolved key changes, including indirectly when another command frees or claims it (enforced by unit tests in `mod.rs`).
- **Command IDs stay stable.** Custom shortcuts are keyed on disk by `FixedCommand::id` and matched by `src/renderer/pages/settings/panes/shortcuts/commands.ts`. Never rename an existing ID; add a new ID for a new command (enforced by unit tests in `shortcuts/commands.rs` and `commands/id.rs`).
