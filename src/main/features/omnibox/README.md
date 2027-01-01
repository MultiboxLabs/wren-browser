# `features/omnibox/`

The omnibox: asking Chromium for suggestions, and opening what is chosen. See [src/main/README.md](../../README.md) for feature rules.

## Owns

- When the omnibox opens and closes, and which page has the keyboard after it (`mod.rs::{show, closed, focus_location_bar}`).
- Queries, suggestions and where a chosen suggestion or bang opens (`mod.rs::{ask, suggestions, open, open_bang}`).
- Pedals, the suggestions that do something: which are suggested, and what Wren's own run (`pedals.rs`).
- Per-window state, held on `BrowserWindow` (`mod.rs::WindowOmnibox`).

## Does not own

- Drawing the field and its list, in `src/renderer/features/omnibox/`, which also matches bangs.
- Its calls and messages, in `ipc/omnibox.rs`.
- What a command does, in `features/commands/`. A pedal only names one.
- Where a new tab goes, in `features/tabs/`.

## Invariants

- **A pedal is Chromium's or Wren's, never a mix.** One that needs an action of Wren's is Wren's own, with its own label and phrases, and Chromium's for the same thing stays off. Wren Runtime doesn't say which shows when one phrase asks for two (Wren's phrases enforced by unit tests in `pedals.rs`, the rest by review).
- **One table of Wren's pedals, and one of Chromium's.** `pedals.rs::OWN` gives both what is suggested and what runs, and an app command runs through `commands::menu_command`, so a pedal and a menu do the same thing. `CHROMIUM` names those of Chromium's that are on, which `mod.rs::open` opens as any suggestion.
- **A pedal is suggested only where it works.** Wren Runtime has one list for every window, so `pedals.rs::applies` decides as the suggestions are read, and `action` again as one of Wren's is chosen, by what its row of the table says it `Needs` and its command's layout gate (enforced by unit tests in `pedals.rs`).
- **Suggestions open through Chromium.** `mod.rs::open` calls `Browser::open_suggestion` instead of navigating to a suggestion's address, so history and search engines learn from the choice (enforced by review).
- **An index counts in the set it was read from.** Opening or deleting a suggestion names its `OmniboxResult`, so a click as the list changes opens nothing else. The index is not the row's place in the list, as pedals are left out of it (enforced by Wren Runtime error, and by `mod.rs::open` for Wren's pedals).
