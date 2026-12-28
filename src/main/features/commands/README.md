# `features/commands/`

Main-menu and shortcut commands, front-window enablement, main-menu orchestration and dispatch. See [src/main/README.md](../../README.md) for feature rules.

## Owns

- Typed command identifiers (`id.rs::FixedCommand`, `id.rs::AppCommand`) and dynamic prefixes (`space:`, `favorite:`).
- Front-window enablement (`front.rs::Front`, single `gate` table behind `acts_on_front`, `is_allowed` and `is_layout_gated`, and `mod.rs::{refresh_front, update_front}`) shared by the main menu, popup menu and shortcuts.
- Main-menu, popup-menu and shortcut orchestration (`mod.rs::update_main_menu`, `mod.rs::popup_menu`, `mod.rs::update_front_menu`), pairing `menus/main_menu/` descriptors with `shortcuts::{set_list, clear_list}` and the app icon menu.
- Cold-launch command buffering (`mod.rs::handle_menu_command`, `replay_pending`) and dispatch (`mod.rs::menu_command`, `mod.rs::shortcut`).

## Does not own

- Building native menu trees, in `menus/main_menu/`.
- Mini Wren-specific overrides (`CloseTab`, `OpenAsTab`, address-bar omnibox), in `features/windows/mini_wren/commands.rs`.
- Default key bindings and user shortcut customisations, in `features/shortcuts/`.

## Invariants

- **Command IDs are persisted data.** `id.rs::FixedCommand::id` strings are stored in `db/shortcuts.rs` and matched by `src/renderer/pages/settings/panes/shortcuts/commands.ts`. Never rename an existing ID; add a new variant instead (enforced by unit tests in `id.rs` and `shortcuts/commands.rs`).
- **One front-gate table.** `front.rs::gate` is the sole source of truth for `acts_on_front`, `is_allowed` and `is_layout_gated`, and `Front.blocked` comes from the key browser window (`active(Kind::Any)`) so a dialog in a background window never blocks Settings, DevTools or Mini Wren (enforced by unit tests in `front.rs`).
- **Live front checks.** `mod.rs::shortcut` computes `front::compute(state)` live rather than reading cached `state.commands.front`, and `mod.rs::run` checks `front::is_allowed` for layout-gated commands.
- **Single dispatch entry point.** Menu bar items, shortcuts and the Windows popup menu all run through `mod.rs::menu_command`; shared window-local and app-wide commands live here, not duplicated in Mini Wren.
- **Stack canvas routing runs first.** `mod.rs::run` must check `canvas_step` before `MoveTabUp`/`MoveTabDown` and `SelectNextTab`/`SelectPreviousTab` when `windows::layout(state).rows` is true.
- **Cold-launch ordering.** `handle_menu_command` buffers non-Quit commands while `ready` is false so later commands cannot overtake buffered ones, and never buffers `Quit`.
