# `features/pins/`

Favourites (profile-wide), space pins, pin folders and the live tabs claimed by open pins. See [src/main/README.md](../../README.md) for feature rules.

## Owns

- Creating, renaming, moving, reordering and deleting pins and folders (`mod.rs`, `moving.rs`, `closing.rs`).
- Opening pins in a window, navigating open pins back to their saved URL, handing an open pin to another tab (`mod.rs::hand_over`), promoting pins to the tab list, and returning a group there that could not be kept as a folder (`list.rs`), and caching open pin metadata (`open.rs`).
- Keeping the favourites set to Keep Tab Warm open in the background of each window (`keep_warm.rs`).
- Reconciling open pin tabs with Chromium tab changes and pinning state (`settle.rs`).

## Does not own

- Persisting pin rows, in `db/pins/`.
- Resolving sidebar drag/drop and item context menus, in `features/sidebar/items/`.
- Storing which tab claims which pin, in `features/tabs/roles.rs`.

## Invariants

- **Pin and claimed tab stay in sync.** Closing a pin's tab leaves the pin unopened; deleting a pin closes its tab (`closing.rs`). `settle.rs::settle` reconciles tab roles and Chromium's pinned flag after every tab change (enforced by `settle.rs` + debug check in `ipc/tabs.rs::role_for_page`).
- **Async close recovery.** A tab closing for a deleted pin takes `Role::Leaving`; if `beforeunload` keeps it open, `closing.rs` releases it back to `Role::Listed` so no tab stays open and hidden (enforced by review + `test:e2e`).
- **Pin tabs are excluded from session restore.** `tabs/roles.rs::claim` sets `session_excluded(true)` so restores never duplicate pin tabs (enforced by `tabs/roles.rs::set_pinned`).
- **Pin shape changes reconcile every Browser.** `open.rs::Kept` is shared across windows, so every shape mutation (`open::set_split`, `open::split_to_tab`, `open::tab_to_split`) updates all `roles::claims_of(state, pin)` across every Browser in sync with `Kept` (enforced by `scripts/check/boundaries.ts`, claim-remapping unit tests in `open.rs`, and review).
- **A favourite kept warm is open once in every window that shows it.** `keep_warm.rs` alone opens one unasked, through the `open` a click uses, and never selects or moves a tab. In place of a tab that has gone, it waits until the window's tabs have been still for `tabs::REPLACE_AFTER`, as a tab added to a closing Browser may keep it open (enforced by review).
- **Broadcast every pin mutation.** Every change calls `ipc::broadcast_pins` once per batch (or, when that is all that changed, `ipc::broadcast_pin_used` for a last-active timestamp and `ipc::broadcast_pin_look` for the title or favicon of an open pin's page) so all windows stay in sync (enforced by review).
