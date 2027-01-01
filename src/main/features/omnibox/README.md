# `features/omnibox/`

The omnibox: asking Chromium for suggestions, and opening what is chosen. See [src/main/README.md](../../README.md) for feature rules.

## Owns

- When the omnibox opens and closes, and which page has the keyboard after it (`mod.rs::{show, closed, focus_location_bar}`).
- Queries, suggestions and where a chosen suggestion or bang opens (`mod.rs::{ask, suggestions, open, open_bang}`).
- Per-window state, held on `BrowserWindow` (`mod.rs::WindowOmnibox`).

## Does not own

- Drawing the field and its list, in `src/renderer/features/omnibox/`, which also matches bangs.
- Its calls and messages, in `ipc/omnibox.rs`.
- Where a new tab goes, in `features/tabs/`.

## Invariants

- **Suggestions open through Chromium.** `mod.rs::open` calls `Browser::open_suggestion` instead of navigating to a suggestion's address, so history and search engines learn from the choice (enforced by review).
- **An index counts in the set it was read from.** Opening or deleting a suggestion names its `OmniboxResult`, so a click as the list changes opens nothing else (enforced by Wren Runtime error).
