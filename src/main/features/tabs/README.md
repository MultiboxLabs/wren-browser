# `features/tabs/`

Tab lifecycle, roles, listed-index moves, groups, splits, Stack rows, closes, history, previews, auto-PiP and input locks. See [src/main/README.md](../../README.md) for feature rules.

## Owns

- Opening, duplicating, selecting, reloading, pinning/unpinning, splitting and copying links for tabs (`mod.rs`, `divider.rs`, `back.rs`).
- Tab role table (`roles.rs::Roles`: `Listed`, `Placeholder`, `Pin`, `Peek`, `Leaving`) and placeholder tab lifecycle (`placeholder.rs`).
- Listed-tab queries, index conversion and moves (`list.rs::listed`, `at_list`, `move_tab`, `move_by`, `move_split`, `move_group`, `bring_in`).
- Tab groups (`groups.rs`), tab closes (`closes.rs::try_close`, `try_close_then`, `close_active`, `clear`, `with_peeks`, `may_ask_before_close`), Stack layout rows (`rows.rs`), archiving (`archive.rs`), unloading (`unload.rs`, the only caller of `BrowserTab::discard`), which tabs have gone unused, for both (`unused.rs`), cross-profile recreation (`recreate.rs`), history (`history.rs`), previews (`previews.rs`), top-edge colour sampling (`top_colour.rs`), media playback tracking/controls (`media.rs`), auto-PiP (`auto_pip.rs`) and tab input locks (`input.rs`).

## Does not own

- Pin definitions and reconciliation, in `features/pins/`.
- Peek navigation interception and pairing, in `features/peeks/`.
- Resolving sidebar drag/drop and item-menu moves, in `features/sidebar/items/`.
- Serialising tab state to pages, in `ipc/tabs.rs`.

## Invariants

- **Single tab-role table.** `roles.rs::Roles` is the sole source of truth for what every tab is. Never infer a tab's role from Chromium's pinned flag, call `set_pinned` outside `roles.rs`, or track roles in a second map; a tab two places describe differently stays open with no row in the sidebar (enforced by `scripts/check/boundaries.ts` + debug check in `ipc/tabs.rs::role_for_page` via `roles::expects_pinned` + `bun run test:e2e`).
- **Public indices count listed tabs only.** Every index passed into `tabs/` is a listed-tab index (excluding pins, peeks and the placeholder). Convert to a Chromium `Browser` index only inside `list.rs::at_list` right before placing a tab (enforced by unit tests + review).
- **Stack rows are independent of Chromium tab groups.** `rows.rs::Rows` alone tracks Stack row membership and card width, and only Stack-mode windows read it. Never reuse Chromium tab groups for Stack rows, or changes in one layout leak into the other (enforced by unit tests + review).
- **Single pre-close, post-close and Browser-teardown paths.** Every tab close request (including forced internal closes for rollback) goes through `closes.rs::try_close` / `try_close_then`, which handles peek expansion in one place. Confirmed closes flow through `mod.rs::changed`, and closed Browsers tear down all tab caches through `mod.rs::browser_closed` (enforced by `scripts/check/boundaries.ts` + review).
- **Every Browser of a browser window has one placeholder, first in its order.** It keeps the Browser open when its last tab goes, so no close or move needs a step for that. `placeholder.rs` alone makes, moves and replaces it, and a Browser that lost one waits before it gets another, as a tab added to a closing Browser may keep it open. It may be active beside other tabs, and the window then shows the space empty: ask `BrowserWindow::active_tab` for the tab on show, never the Browser (enforced by review + `test:e2e`).
- **Single visible-tab definition.** `mod.rs::shown` (active tab, split partner, and backing tabs behind an active peek) is shared by Clear, Archive, Unload and Previews; Archive and Unload decide per row including all covering peeks (enforced by unit tests + review).
- **Peek-aware tab activation.** Route tab activations through `mod.rs::activate`, which activates any peek covering the tab (or its split partner) so a backing tab never flickers in front of its peek (enforced by review).
- **Skip keyboard hand-back on New Tab pages.** `input.rs::give_back_keyboard` skips New Tab pages so closing the omnibox or find bar does not immediately refocus the omnibox (enforced by review).
