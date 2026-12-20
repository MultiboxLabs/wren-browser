---
name: writing
description: Wren Browser's conventions for user-facing UI text (src/strings/en/), public docs (README.md, docs/), and release notes. Not needed for routine code comments, local plans, or everyday commit messages.
---

# Writing for Wren Browser

Lightweight conventions for text people see in Wren and in public docs. Write plainly and naturally, like a knowledgeable person explaining to another. Avoid em dashes (`—`), marketing fluff, and over-policed prose.

## Naming, spelling and accuracy

- **Names.** Use **Wren** in the UI and release notes, and **Wren Browser** where distinguishing the project from **Wren Runtime** (always capitalised, never "the Wren runtime"). Keep code identifiers exact (`wren` crate and CLI, `wren://`, `Wren.app`).
- **Chromium and Chrome.** Chromium is the engine. Use Chrome only for Chrome's own things, such as the Chrome Web Store and `chrome://` pages.
- **Other browsers.** Never name a browser Wren takes its design from in the UI, docs, plans, comments or commits. Naming import sources (as on `wren://migrate`) is fine.
- **British spelling.** Use British spelling in UI text and prose (colour, favourite, licence, behaviour, notarise). Keep code identifiers as written (such as CSS `color`).
- **Verify against source.** Check every command, path, setting behaviour and default in the code, and verify Wren Runtime claims against `.wren/runtime/`. State limits plainly: Wren runs on macOS on Apple silicon today, and Windows and Linux are planned.

## UI text (`src/strings/en/`)

Match macOS System Settings and menu phrasing so Wren sits beside native apps without standing out.

- **Case and punctuation.** Use title case for names (buttons, menu items, window and dialog titles, setting names, icon button labels) and sentence case with a full stop for descriptions and dialog messages. Use curly apostrophes and quotes (`’`, `“ ”`) in UI text, and straight quotes in Markdown and code.
- **Ellipses.** End commands that open a form or check (`New Profile…`, `Check for Updates…`) and input placeholders (`Search…`) with the single ellipsis character `…`, never three dots.
- **Icon buttons.** Reuse one string for both the tooltip and `aria-label`, with no full stop.
- **Voice.** Address the person as "you" and "your" and call the browser Wren. Never say "the app", "the browser", "the user", or code terms (`Browser`, `web view`, `IPC`). Keep errors and prompts calm, with no exclamation marks, jokes, "Oops", or emoji.
- **Windows.** Where Windows says it differently, give the Windows text a key of its own beside the macOS one, as `showInFinder` and `showInExplorer` are. Windows apps say Exit (not Quit Wren), Ctrl+T and Ctrl+Shift+N (not ⌘ symbols), File Explorer (not Finder), and Settings.
- **Settings and choices.** Name the feature people recognise (such as "ad blocker" or "password manager") and say what happens when turned on and what happens to existing data when turned off. Avoid "Off, ..." sentence openers.

## Public docs and release notes

- **Root `README.md`.** Keep it short and scannable for someone deciding whether to try Wren: opening sentence, one short paragraph on the problem Wren solves, download link, concise feature bullets, and minimal build commands linking to `docs/development.md`. Keep build mechanics out of `README.md`.
- **Pages in `docs/`.** Focus each page on getting a maintainer through one task, leading with what the task achieves and the steps.
- **Release notes.** Describe what people can do now in the UI's words and where to find it. Leave out internal refactors and file names.
- **Folder READMEs in `src/main/`.** Keep each under about 20 lines: what the folder is, what belongs in it, what goes elsewhere, and its rules. Never list files or functions, as `mod.rs` already does.
