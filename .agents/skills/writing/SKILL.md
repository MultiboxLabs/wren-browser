---
name: writing
description: Wren Browser's conventions for user-facing UI text (src/strings/en/), public docs (README.md, docs/) and release notes, and its short standard for rules, READMEs, code comments and commit messages. Load it before writing any of them.
---

# Writing for Wren Browser

Lightweight conventions for text people see in Wren and in public docs, and for the text agents and maintainers work from. Write plainly and naturally, like a knowledgeable person explaining to another. Avoid em dashes (`—`), marketing fluff, and over-policed prose.

## Naming, spelling and accuracy

- **Names.** Use **Wren** in the UI and release notes, and **Wren Browser** where distinguishing the project from **Wren Runtime** (always capitalised, never "the Wren runtime"). Keep code identifiers exact (`wren` crate and CLI, `wren://`, `Wren.app`).
- **Chromium and Chrome.** Chromium is the engine. Use Chrome only for Chrome's own things, such as the Chrome Web Store and `chrome://` pages.
- **Other browsers.** Never name a browser Wren takes its design from in the UI, docs, plans, comments or commits. Naming import sources (as on `wren://migrate`) is fine.
- **British spelling.** Use British spelling in UI text and prose (colour, favourite, licence, behaviour, notarise). Keep code identifiers as written (such as CSS `color`).
- **Verify against source.** Check every command, path, setting behaviour and default in the code, and verify Wren Runtime claims against `.wren/runtime/`. State limits plainly: Wren ships for macOS on Apple silicon today, its Windows port is under way, and Linux is planned.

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

## Rules, READMEs, comments and commits

- **A rule gives its reason and what to do instead.** "Never import `radix-ui` outside `components/ui/`. Use or add a wrapper there, so every control looks and behaves the same." An agent that knows the reason handles the case the rule did not name. Where a broken rule shows, name the symptom.
- **Be exact.** Name the function, the file and the command, and give commands in a form to copy.
- **A folder's README stays still.** Under about 20 lines: what the folder is, what belongs in it, what goes elsewhere, and its rules with their reasons. It names a file or a function only when a rule is about it, as `mod.rs` has the list.
- **A file opens with what it is for. A doc comment states a contract. A comment in code says why,** not what the line plainly does. Change a comment in the same edit as its code.
- **A commit message is a short subject,** as a person would write it: `fix: keep peek edges in sync`. `feat:` is behaviour a person can see that wasn't there, `fix:` is behaviour that was wrong, and `chore:` is everything else. Lowercase, names included. When the subject can't hold the reason, add a description of one to three sentences that says why. Never list files or repeat what the diff shows.
