# Renderer layout: one question for each folder

## Progress and current state

- **Status:** approved by the user on 28 December 2026. Not started, and no code has changed. The first of two plans: this one moves files, and [renderer-refactor.md](renderer-refactor.md) changes what is in them.
- **Written against:** `957765a3`, after five read-only inspections that between them covered all of `src/renderer/` but most of `pages/game/`.
- **Next step:** this plan waits for stage 1 of the refactor, its fixes. Before stage 1 here, ask the user whether anyone has renderer work under way, on this Mac or on the Windows laptop. They have not said yet.

## Goal and non-goals

`components/` has no definition today. It holds generic controls and whole parts of the browser, and 75 of its 200 source files are plain `.ts`. `state/` holds stores, and also window rules, a page's flow and an animation. Afterwards each folder answers one question, and nothing a person can see changes.

Out of scope: any change inside a file but its imports, its comments' paths, and the few splits listed below. `src/main/`, but for paths it names.

## The layout

| Folder        | What goes there                                                                                     |
| ------------- | --------------------------------------------------------------------------------------------------- |
| `pages/`      | One folder for each `wren://` page, with what only that page uses                                   |
| `features/`   | A part of the browser, with all that is its own: what draws it, hooks, motion and logic             |
| `components/` | What draws, and that an unrelated part of Wren could plausibly use: `ui/` and `icons/`              |
| `stores/`     | What the app has told the page, and the hooks that read it                                          |
| `hooks/`      | Hooks that name no part of Wren, and that an unrelated part could plausibly use. They read no store |
| `ipc/`        | Calls to the main process                                                                           |
| `utils/`      | Plain functions: no hooks and no components                                                         |

`e2e/`, `perf/`, `data/` and `assets/` stay as they are.

- **A helper that belongs to one thing sits beside it,** as `useDialogTurn` does to the dialog and `useCanvas` to the canvas.
- **A general hook goes in `hooks/` from the start, even with one user.** Left beside that user, nobody finds it or remembers to move it, and the next one to need it writes a second. So `useAnswerKeys` goes there, though only onboarding uses it today.
- **Generic props don't make a control.** `notes.tsx` takes only `playing`, `hidden` and `children`, but only the media player uses it, so it belongs there. A sample on the design page is not a use.
- **In `components/ui/`, a control of more than one file has a folder,** its stylesheets counted. No index files.
- **A feature with one main component names it after the folder.** `sidebar/` keeps `rows/`, `drag/` and `spaces/`. The others stay flat.
- **`icons/icons.tsx` is Wren's icon set** and stays whole, though some icons have one user.

## Where each file goes

Tests and stylesheets go with their source. A file not named here follows its folder. On this Mac alone, `.agent/local/renderer-inspection/` has a table of every file from the inspections. Where it differs from this plan, this plan is right.

**`components/` to `features/`, whole:** `address`, `apple-sign-in`, `canvas`, `downloads`, `icon-picker`, `library`, `media`, `migrate`, `omnibox`, `peek`, `sidebar`, `space`, `strip`, `tab-switcher`, `tab-view`, `theme-picker`, `window`. Plus `mini-wren`, which the refactor fills (its stage 6).

**`components/settings/` to `pages/settings/`.** `shortcut-field`, `shortcut-search`, `header-search` and `key-recorder` go with `panes/shortcuts.tsx` into `panes/shortcuts/`. No names collide.

**Out of the folder they are in:**

| From                    | File                                                                      | To                                                                          |
| ----------------------- | ------------------------------------------------------------------------- | --------------------------------------------------------------------------- |
| `components/ui/`        | `notes`                                                                   | `features/media/`                                                           |
|                         | `anchor`                                                                  | `features/address/`                                                         |
|                         | `history-buttons`                                                         | `pages/settings/`                                                           |
|                         | `keyboard`, `hold`                                                        | `hooks/use-keyboard-while`, `hooks/hold`                                    |
|                         | `answer-keys`, `safe-triangle`                                            | `hooks/use-answer-keys` (whole, with `answerOf`), `hooks/use-safe-triangle` |
|                         | `tab-input-lock`                                                          | `ui/dialog/`, its type to `ipc/tab-input-lock`                              |
|                         | `press`                                                                   | `utils/press`, `restingBox` to `ui/button/`                                 |
| `components/icons/`     | `media-icons`, `side-icon`                                                | `features/media/`, `features/sidebar/`                                      |
| `components/sidebar/`   | `reveal`, `drag/edge-scroll`                                              | `hooks/use-reveal-active`, `hooks/use-edge-scroll`                          |
|                         | `drag/drag-hold`                                                          | `utils/`                                                                    |
|                         | `footer`, `list-edge.ts`                                                  | `footer-button.tsx`, `list-edge.tsx`, in the same folder                    |
| `components/downloads/` | `section`, `filter`                                                       | `features/library/downloads-section`, `downloads-filter`                    |
| `components/space/`     | `theme-swatch`                                                            | `features/theme-picker/`                                                    |
| `state/`                | `margins`, `layout-mode`, `window-buttons`, `window-corner`, `edge-hover` | `features/window/`                                                          |
|                         | `address-bar`, `top-colour`                                               | `features/address/`                                                         |
|                         | `items`                                                                   | `features/sidebar/`                                                         |
|                         | `migrate`                                                                 | `features/migrate/use-migrate`                                              |
|                         | `tab-input-lock`                                                          | `ipc/`                                                                      |
|                         | the rest                                                                  | `stores/`. The refactor splits what holds two things                        |
| `utils/`                | `now`, `extent`, `theme/aspect`                                           | `hooks/use-now`, `use-extent`, `use-aspect`. `ago` to `utils/ago`           |
|                         | `bangs`                                                                   | `features/omnibox/`                                                         |
|                         | `theme/ink`                                                               | `features/address/`                                                         |
|                         | `theme/theme-pad`, `theme/theme-presets`                                  | `features/theme-picker/`                                                    |

**Folders in `components/ui/`:** `button/` (with `button-group`), `dialog/` (with `dialog-turn`), `popover/` (with `popover-shape`), `popover-menu/`, `tooltip/` (with its store and surface), `menu/`, `slider/`, `switch/`, `toast/`. One file each, and flat: `checkbox`, `glyph`, `hover-card`, `keycap`, `resize-handle`, `scroll-area`, `text-field`, and the shared `surface.css` and `fluent.css`.

## Settled with the user

Don't reopen these. Each was discussed and chosen.

- **`features/` and `stores/`** by those names, after a layout with only `components/` and `hooks/` was tried and dropped: most of `canvas/` draws nothing, so it is no component.
- **A general hook goes in `hooks/` even with one user.** The user's reason: people forget to move it later.
- **`icon-picker` is a feature,** as it picks only a space's icon. **`drop-mark` stays in `features/sidebar/drag/`,** as only the sidebar and strip draw it. **The tab input lock goes with the dialog,** the only thing that takes it.
- **`features/mini-wren/`** is added. `pages/ui/mini-wren.tsx` stays, and only puts it together.

## Stages

Each is one commit with a working app. About 235 TypeScript files move, and their stylesheets. Land them together, while nobody has renderer work under way here or on the Windows laptop: ask the user first. Use `git mv`.

1. **Whole folders.** `features/`, `stores/`, and `components/settings/`. The README's layout table changes in the same commit, as it would be false without.
2. **Single files,** by the table above.
3. **`hooks/`, and the folders in `components/ui/`.**
4. **The rules.** The points under the layout's table go in the README.

What breaks if it is missed:

- **`cargo test`:** `include_str!` names `state/shortcuts.ts` in `src/main/features/shortcuts/commands.rs:479` and `components/icon-picker/catalog.ts` in `src/main/features/import/land/spaces.rs:200`.
- **`bun run codegen:ipc --check`:** comments in `src/main/db/settings.rs` name renderer files and are copied into `ipc/client.ts`. Run the codegen and commit both.
- **The look:** `index.css` imports 40 or so stylesheets, and their order decides which rule wins. Change paths, never the order: each base sheet stays before its platform's, and `onboarding.css` after `switch`'s.
- **The import rule:** tried with these paths, only `space.tsx` breaks it, until 3c of the refactor. The type in `tab-input-lock` does too unless it moves to `ipc/` in the same commit.
- **The React Compiler check:** `scripts/check/compiler.ts` names `components/sidebar` and `state`. Have it cover `features/`, `components/`, `stores/` and `hooks/`, but for a list of the files it can't compile today: `canvas/canvas`, `strip/drag`, `omnibox/field`, `omnibox/bangs`, `peek/peek`, `peek/closing`, `tab-switcher/recent`, and in `theme-picker/`, `noise-dial`, `color-pad` and `theme-picker`. Run it to confirm the list, which only ever gets shorter.
- **`e2e/` and `perf/`:** they import marks from the sidebar's files, and several selectors are written out by hand. No attribute, ID or label changes in this plan.
- **Text that names a path:** `.agent/traps.md`, `.agents/skills/tile-icons/`, `WINDOWS_CHECKLIST.md`, the READMEs, `scripts/check/`, and comments in `src/main/`.

## Verification

- **Each stage:** `bun run check && bun run test:ts && bun run test:cargo && bun run format`, with exit codes reported. On the Windows laptop, `bun run check` and `bun run test:cargo` after the last.
- **No behaviour changed:** `git diff -M` of each commit shows renames, imports, paths and the listed splits, and nothing else.
- **The user:** open a browser window, a stack, Settings, onboarding, `wren://migrate` and a Mini Wren, in light and dark, on macOS and on Windows. A stylesheet lost or out of order shows here, and in no check.
