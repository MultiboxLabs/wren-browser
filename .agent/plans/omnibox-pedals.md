# Omnibox pedals

## Progress and current state

- **Status:** in progress. Stages 1 and 2 are committed: `chore: open the library by one event`, `fix: never duplicate an empty space's placeholder` and `feat: add pedals to the omnibox`. They pass the checks on macOS. The user has seen pedals listed in the app. What each does, and the last round of changes, is not confirmed. Nothing was built on Windows.
- **Next step:** stage 3. Run each of Chromium's four pedals in the app and see where it opens.
- **Found:** `manage-spaces` is already an item ID of a space's menu, so the command is `ShowSpaces` (`show-spaces`).

## Goal and non-goals

Today the omnibox only opens pages. Wren Runtime can also suggest pedals, which are suggestions that do something, but it suggests none until the app calls `MainThread::set_pedals`, and Wren never does.

With pedals, a suggestion that is one of a pedal's phrases lists it, and choosing it runs it.

**Sixteen of Wren's own** (`SuggestionKind::AppPedal`):

| Pedal                      | Runs                                  |
| -------------------------- | ------------------------------------- |
| Open Library               | `FixedCommand::ShowLibrary`, new      |
| Open Downloads             | `FixedCommand::ShowDownloads`         |
| Manage Spaces              | `FixedCommand::ShowSpaces`, new       |
| Open Settings              | `FixedCommand::ShowSettings`          |
| Developer Tools            | `ChromiumCommand::DeveloperTools`     |
| Copy URL                   | `FixedCommand::CopyUrl`               |
| Manage Extensions          | `FixedCommand::ManageExtensions`, new |
| New Window                 | `FixedCommand::NewWindow`             |
| New Incognito Window       | `FixedCommand::NewIncognitoWindow`    |
| New Mini Wren              | `FixedCommand::NewMiniWren`           |
| Duplicate Tab              | `FixedCommand::DuplicateTab`          |
| Toggle Sidebar             | `FixedCommand::ToggleSidebar`         |
| Toggle Full Screen         | `FixedCommand::ToggleFullScreen`      |
| Import from Other Browsers | `FixedCommand::Import`                |
| Set as Default Browser     | `FixedCommand::SetDefaultBrowser`     |
| Check for Updates…         | `FixedCommand::CheckForUpdates`       |

**Four of Chromium's** (`SuggestionKind::Pedal`), with its label, phrases and action: `ClearBrowsingData`, `ViewHistory`, `ManagePasswords`, `ManageSiteSettings`.

Settled with the user:

- **A pedal is Chromium's or Wren's, never a mix.** One that needs an action of Wren's is an app pedal with its own label and phrases. Chromium's pedal for the same thing (`ManageSettings`, `ManageDownloads`, `NewIncognitoWindow`, `SetDefaultBrowser`, `Update`) stays off, so no phrase asks for two.
- **No `ManagePasswords` while the password manager is off** in Wren's settings.
- **Whole phrases only.** A pedal shows under a suggestion whose whole text is one of its phrases, but for case and small words: what was typed, or a search Chromium suggests, so it can come before the typing is done. Never under one Chromium marks as a thing it knows of ("Duplicate"), so one can go again as such a suggestion takes a plain one's place.
- **Completions are Chromium's.** One can show and go as Google's answer replaces Chromium's first. That is how Chromium has it, and Wren leaves it so.

Not included:

- Matching commands as they are typed, as a command palette does.
- `Translate`. Wren Runtime ships without the Google API keys it needs (`.wren/runtime/docs/limitations.md`).
- Default keys, main-menu items or Settings ▸ Shortcuts rows for the three new commands.

## Read first

- `src/main/README.md`, and the READMEs of `features/commands/`, `features/downloads/`, `features/settings/`, `features/shortcuts/`, `features/analytics/`, `ipc/` and `menus/`. `src/renderer/README.md`.
- `.wren/runtime/docs/omnibox.md` (Pedals), `.wren/runtime/include/WrenOmnibox.h`, `.wren/runtime/wren-rust/src/pedals.rs`.
- `src/main/features/omnibox/mod.rs` (`open`) and `pedals.rs`, `features/commands/mod.rs` (`run`), `features/commands/front.rs` (`gate`).
- `src/renderer/features/omnibox/items.ts` and `row.tsx`, `src/renderer/features/sidebar/presentation.ts`.
- `.agents/skills/writing/SKILL.md` before the labels and phrases.

## Decisions

1. **`features/omnibox.rs` becomes the folder `features/omnibox/`.** Recommended: the pedal table is a second cohesive part, and `mod.rs` is already over 450 lines without its tests. It gets a README, as other feature folders have. The alternative is to keep it all in one file.
2. **One event opens the Library.** Recommended: `library.reveal` in a new `ipc/library.rs` replaces `downloads.reveal`, and carries nothing (the section it was last on), the spaces, or the downloads with an optional download. Adding a second event beside `downloads.reveal` is smaller, but leaves two ways to open the Library.
3. **Analytics counts that a pedal was chosen, not which.** Recommended: one `OmniboxPick::Pedal`. Naming each would show which are used, and can be added later.

## Where it lands

| Piece                                           | Home                                            | Why there                                                             |
| ----------------------------------------------- | ----------------------------------------------- | --------------------------------------------------------------------- |
| Pedal table, `pedals::set` and `pedals::run`    | `features/omnibox/pedals.rs`, new               | `src/main/README.md`: the omnibox owns opening suggestions            |
| `ShowLibrary`, `ShowSpaces`, `ManageExtensions` | `features/commands/id.rs`, `front.rs`, `mod.rs` | `commands/README.md`: typed command IDs, one gate table, one dispatch |
| `library.reveal`                                | `ipc/library.rs`, new, and `contract.rs`        | `ipc/README.md`: one contract file per JS namespace                   |
| `Kind::Pedal`                                   | `ipc/omnibox.rs`                                | The page draws by kind                                                |
| Labels and phrases                              | `src/strings/en/address.json`, `omnibox.pedals` | `AGENTS.md`: UI text. Reuse a menu's key where the label is the same  |

- **One source for the list.** `pedals.rs` has one table: each row's action, what it needs (`Needs`), icon, label and phrases. What is given to `set_pedals`, and what runs, both come from it. An app command's pedal ID is `FixedCommand::id`.
- **Running one.** `omnibox::open` sees `AppPedal` and, instead of `open_suggestion`, records the choice, stops the query, gives the page the keyboard back and calls `pedals::run`. That calls `commands::menu_command` with the omnibox's Browser, so a pedal and a menu item do the same thing. It is `commands/README.md`'s single dispatch entry point. Developer Tools calls `Browser::run_chromium_command`, as it has no `FixedCommand`.
- **Manage Extensions** calls `settings::open_link(Link::Extensions)`, which Settings calls today.
- **New calls between folders:** `omnibox` to `commands` (`menu_command`), `app` to `omnibox` (`pedals::set`), `omnibox` to `settings` (`can_set_default_browser`, which the menu asks too), `commands` to `ipc` (`send_library_reveal`, in place of `send_reveal`).
- **No new `State` field.**

Rules the code must keep:

- **The Library needs the sidebar.** `ShowLibrary` and `ShowSpaces` take `ShowDownloads`' gate in `front.rs` (`front.layout.sidebar`). A layout without the sidebar never suggests one that does nothing.
- **No `ManagePasswords` while the password manager is off.** It is left out when `Settings::password_manager` is false. Chromium doesn't report a change made on its own pages (`features/profiles/filling.rs`), so the pedal follows Wren's setting alone.
- **A pedal shows only where it would do something.** `Wren_SetPedals` has one list for the whole app, so `pedals::set` gives every pedal once, at startup, and `pedals::action` leaves out as each list is read those that would do nothing from that window: with no updater, where Wren is the default browser or policy keeps it, with no page or address, in a Mini Wren, or in a layout without the sidebar. Each suggestion carries its index in Chromium's set, as rows are left out. The list is then one shorter, as Chromium drops its last suggestion for a pedal.
- **Mini Wren.** Library commands go to the last tabbed window, as `ShowDownloads` does, and are left out if none is open. Copy URL and Developer Tools act on the Mini Wren's page. Duplicate Tab and Toggle Sidebar are left out.
- **Modifiers do nothing to an app pedal.** ⌘ would otherwise leave the omnibox open. `howOpens` in `items.ts` opens one as `default` whatever is held.
- **The omnibox for a new tab must not replace the page** with Chromium's history or settings. Stage 3 finds out where each of Chromium's four opens, for every `Disposition`, before settling `omnibox::open` for `Pedal`.

## Stages

1. **`chore:` one way to open the Library.** Move `omnibox.rs` to `omnibox/mod.rs` with its README. Add `library.reveal`, move `ShowDownloads` and `downloads/shelf.rs` to it, and delete `downloads.reveal`. Nothing changes for the user.
2. **`feat:` Wren's own pedals.** The three commands, `pedals.rs`, `Kind::Pedal`, its icon in `row.tsx`, the strings, analytics, and the stale "Pedals are off" comments in `event.rs` and `ipc/omnibox.rs`.
3. **`feat:` Chromium's pedals.** Turn on the four, one at a time. Leave out any that opens UI Wren doesn't draw or a page that doesn't work, and record which here.

## Verification

- **Each stage:** `bun run codegen:ipc`, `bun run check`, `bun run test:ts`, `bun run test:cargo`, `bun run format`. The same on Windows before calling it done there.
- **Unit tests:**
  - No phrase, ID or label appears twice in the table, and none is empty.
  - Every command in the table round-trips through `FixedCommand::from_id`.
  - Without a sidebar, the pedals given leave out Library, Downloads, Manage Spaces and Toggle Sidebar.
  - With the password manager off, `ManagePasswords` is left out.
  - The new commands are in `ALL_FIXED` and the sidebar gate's tests.
  - `howOpens` ignores modifiers for a pedal.
  - A pedal is left out wherever what it needs is missing.
- **Ask first:** `bun run test:e2e --scenario omnibox-find` and `--scenario downloads`.
- **For the user to try:**
  - Each pedal, from ⌘T and from ⌘L. The omnibox closes and the right thing has the keyboard.
  - Copy URL and Developer Tools on a page, and in a space with no tab open, where they should do nothing.
  - Open Library, Downloads and Manage Spaces from a Mini Wren and an incognito window.
  - Switching to the Stack layout and back: the three Library pedals and Toggle Sidebar go and return.
  - Turning the password manager off and on in Settings: its pedal goes and returns from the next thing typed.
  - Clicking a finished download still opens the Library at it.
- **Unverified:** where Chromium's four pedals open, and everything on Windows.
