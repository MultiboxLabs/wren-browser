# `features/sidebar/`

Sidebar persistence, dock/undock analytics and sidebar drag/drop and item-menu resolution. See [src/main/README.md](../../README.md) for feature rules.

## Owns

- Saving sidebar state and recording dock/undock analytics (`mod.rs::save_state`).
- Interpreting sidebar drops, multi-item moves and item context-menu moves (`items/mod.rs::move_item`, `move_items`, `ask_and_move`, `add_address`), including cross-window and cross-profile transfers (`items/crossing.rs`, `items/carry.rs`, `items/together.rs`).

## Does not own

- Rendering the sidebar, in `src/renderer/components/sidebar/`.
- Floating-sidebar pointer hover detection, in `features/windows/window/hover.rs`.
- Executing tab moves or pin updates, in `features/tabs/` and `features/pins/`.
- Writing sidebar state to disk, in `db/`.

## Invariants

- **One place decides what a drop or item move means.** `items/` resolves every drop and item-menu move into concrete calls on `features/tabs/` or `features/pins/`, so `tabs/` and `pins/` never duplicate placement rules (enforced by review).
- **Moves are counted once, here.** Both drag/drop and item menus route through `items/`, which records move analytics once rather than in each caller (enforced by review).
