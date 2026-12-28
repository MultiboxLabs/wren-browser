# Design system: one control for each job

## Progress and current state

- **Status:** approved on 28 December 2026, with every decision as recommended. It starts from `5d8679f1`, where `bun run check` passes.
- **Done:** stage 1. The fuller design page showed a disabled `solid` button with no readable label, fixed on its own.
- **Stage 2** is done, and the user has seen it. With it, the address on the omnibox's selected row went from 60% to 80% white, and a disabled field's placeholder takes `fg-4`.
- **Stage 3** is done. `cn` reads the theme's sizes, corners and shadows from the CSS but not its durations, so its config takes any `duration-*`.
- **Stage 4** is done. The large button on `wren://migrate`, the grip on the address bar atop a page and the close button on the default browser card also needed no layout of their own. 16 uses of `shape="none"` are left, each a drawing or a size of its own.
- **Stage 5** is done. The bug was real: pressed in headless Chrome, Escape closed a popover with a search typed in it, and now clears the search first. Settings' search on macOS has this field's clear button in place of Chromium's.
- **Stage 6** is done, over native radio buttons and not Radix, whose radio keeps Return, which in onboarding presses a step's default button. Passing over several browsers with the arrows is harmless: each is only read, and kept by its own ID.
- **Stage 7** is done. Seen in headless Chrome with a stand-in for the app, `wren://migrate` looks as it did, but for its clearer text and slightly lighter groups in dark.
- **Stage 8** is done.
- **Stage 9** is done: 20 files are left on `STANDS_ALONE`, each with its reason.
- **Verified on macOS:** `bun run check` and 370 unit tests. In headless Chrome, with stand-ins for the app: the design page, onboarding, `wren://migrate`, Settings' search, Escape in a popover and a dialog, and the arrow keys in every choice.
- **Not yet seen in Wren:** the sidebar's rows, the Library, downloads, the update card, page info, a peek's buttons. Nothing was seen on Windows. `test:e2e` and `test:perf` have not been run.
- **Next step:** the user tries it and says whether to run those two. Then this plan becomes a record in `completed/`.

## Goal and non-goals

Wren's colours, surfaces and platform styles work and stay. What is wrong is at their edges:

- **Controls are written by hand.** 28 files in `features/` and `pages/` hold their own `<button>`, `<input>` or control role. Some have to. The rest lack what the shared control has: the press, the focus ring, the arrow keys.
- **`Button` lacks shapes people need,** so 24 uses lay it out by hand with `shape="none"`, several of them alike.
- **Faint text is hard to read.** `fg-3` is about 3.4:1 on white, and an address in the omnibox's list (`palette-dim`) 2.7:1. Small text needs 4.5:1.
- **One-off sizes.** 21 text sizes in pixels, 31 corners in pixels, and ten durations between 100 and 350ms.
- **Nothing stops the next one.** `bun run check` guards Radix and imports, not hand-made controls.

After this, a control in a feature or a page comes from `components/ui/`, or is on a short list that says why not, and `bun run check` fails on any other.

**Not in this plan:** a new look; the colour, surface, glass and Fluent layers; corners and motion already tuned for one thing (the sidebar's tabs, springs, `row-motion.ts`); Settings' own rows and sizes, which copy each platform's; `wren://game`; the main process.

## Read first

- [AGENTS.md](../../AGENTS.md), [src/renderer/README.md](../../src/renderer/README.md) and the "Renderer and UI" part of [traps.md](../traps.md).
- `src/renderer/index.css`, `components/ui/button/button.tsx`, `components/ui/surface.css`, `components/ui/palette.css`, `pages/design/samples.tsx`.
- `scripts/check/boundary-rules.ts` and its test.

## Decisions

1. **Stronger faint text.** Recommended, as opacities of black or white:

   | Tone                          | Light now | Light new | Dark now   | Dark new |
   | ----------------------------- | --------- | --------- | ---------- | -------- |
   | `glyph-2` (icons, addresses)  | 0.57      | 0.68      | 0.6        | 0.68     |
   | `glyph-3` (headings, hints)   | 0.45      | 0.58      | 0.45       | 0.55     |
   | `glyph-3` on a surface        | 0.54      | 0.6       | 0.52       | 0.57     |
   | `palette-dim`, `-placeholder` | 0.38, 0.4 | 0.58      | 0.33, 0.55 | 0.55     |

   `glyph-3` then passes 4.5:1 from white down to a mid-light grey (200), and up to a dark grey (60). `glyph-2` rises too, or the two would look alike. `glyph-4` is for what is disabled and stays. With Increase Contrast, `glyph-2` and `glyph-3` are solid everywhere, as the page's address bar has them today. This changes the whole app a little, so stage 2 stops for the user to look.

2. **Keep the named corners, move the one-offs onto them.** Recommended over cutting the names down to a few steps: the history shows several were tuned on purpose. A one-off takes the nearest name, mostly within 2px. One new name, `--radius-mark` (4px), is for a checkbox, a keycap and other small marks.

3. **Four durations:** `quick` 120ms, `fade` 150ms, `move` 200ms, `slow` 300ms, as `--transition-duration-*` in `index.css`. Recommended for CSS transitions only. Motion's timings in TypeScript belong to the thing that moves and stay.

4. **Theme picker's buttons become `Button`,** its palette setting the shared tokens (`--hover`, `--glyph`) on the picker, as `.surface` does. Recommended, as its own stage, so it can be dropped. Its pad, sliders, dial and presets are drawings the hand moves, and stay.

5. **A rule and a check.** This replaces "Keep Radix UI in `components/ui/`" in `src/renderer/README.md`, in a commit of its own:

   > **Build controls from `components/ui/`.** One written by hand misses what the shared one has: the press, the focus ring, the arrow keys, the resting box a popover hangs off. Outside that folder, never import `radix-ui`, write a `<button>` or an `<input>`, or give an element a control's role. Use the control there, or add the shape it lacks. One that must stand alone is listed with its reason in `scripts/check/boundary-rules.ts`, which enforces this.
   >
   > **Take text sizes, corners and durations from the theme,** never in pixels or milliseconds in a class, so that a change to one reaches all. What only one drawing has goes in its own `.css`.

   The need: the 28 files above.

6. **`Button` goes from eleven variants to eight.** `quiet` becomes `plain`, as the user saw no difference: its fills were 2 to 5% fainter. `glass` and `overlay` are one button, a peek's, which picks by whether Wren can draw glass (`drawsGlass`): `overlay` makes that choice itself. `faint` (extensions, permissions) becomes `filled`, a little stronger. `bright` and `solid` have one use each and stay, as each is on a colour no other reads on.

## Where it lands

All in `src/renderer/`. No main-process file, `State` field or IPC call changes.

| Piece                                                           | Home, and the README line that gives it one                                                     |
| --------------------------------------------------------------- | ----------------------------------------------------------------------------------------------- |
| `Button` shapes `small` (22px), `row`, `inline` (as its text)   | `components/ui/button/button.tsx`                                                               |
| `SearchField`, and the bare `SearchInput` in it                 | `components/ui/search-field.tsx`: "shared controls". Replaces `pages/settings/search-input.tsx` |
| `RadioGroup`, `RadioOption`, with no look of their own          | `components/ui/radio-group.tsx`: used by onboarding, migrate and the theme picker               |
| `Segmented`                                                     | `components/ui/segmented.tsx`: one user today, but "an unrelated part could plausibly use" it   |
| `ListRow`, a tile and two lines, selected or not                | `components/ui/list-row.tsx`: the Library's and the downloads' rows                             |
| Group, row, progress and the button that chooses extensions     | `features/migrate/things.tsx`: both pages that bring things over already share that folder      |
| Page type (`--text-page-title`, `-heading`, `-body`, `-detail`) | `index.css`, from onboarding's four, now that `wren://migrate` reads them too                   |

One source for each list: the design page's button samples are typed by `ButtonVariant` and `ButtonShape`, so `tsc` fails on one left out. `pages/design/theme-names.ts` lists the theme's names. `design.test.ts` beside it reads the CSS and `components/ui/`, and fails when a name or a control is missing from the page.

## Stages

Each ends in a working app and one commit, unless it says otherwise.

1. **`chore:` one list of names.** Cut `font-size`, `rounded` and `shadow` from `utils/cn.config.ts`, which `cn` already reads from `index.css`. Tried on every pair of the theme's 38 names: the merging is the same without them. Correct its opening comment, and add a test of a few pairs. On `wren://design`, show what is missing: `overlay`, `glass`, dialog, popover, tooltip, toast, keycap, loading, and more of what is disabled.
2. **`fix:` readable faint text.** Decision 1, in `index.css`, `surface.css` and `palette.css`. `features/address/ink.ts` holds the same tones as targets (`TONES`): raise `second` to 87 and `third` to 76, and its test with them. Settings' own `--settings-label-2` is measured and changed only if it falls short. **Stop here for the user to look.**
3. **`chore:` sizes from the theme.** Decisions 2 and 3, and the page type. Add `--text-mini` (10px) for a keycap and the media player's times. Migrate's 44px heading is its own, in `migrate.css`. Check that `cn` merges `duration-quick` with `duration-150`.
4. **`chore:` buttons.** Decision 6, then the three shapes. Move onto them: the sidebar row's close and mute buttons, the Library's edit, delete and action rows, the update card's rows, page info's permission rows and its section's action. The extension's pin badge becomes a `Button` too.
5. **`fix:` one search field.** `SearchField` for the Library, the icon picker and Settings' sidebar. `SearchInput` alone in the folder menu and Settings' title bar, which have frames of their own. Each keeps its `aria-label`, which the tests and `bun run shots` select by. **A likely bug goes with it:** the icon picker means Escape to clear the search before it closes the popover, but Radix hears Escape first, on the document as it goes down, so the popover should close at once. The popover, dialog and hover card leave Escape to a search field with text in it.
6. **`fix:` choices by keyboard.** Onboarding's four steps, migrate's browsers and the theme picker's appearances say they are radio groups but have no arrow keys. `RadioGroup` gives them one tab stop and the arrows. Choosing a browser reads what it holds, so check that passing over several is harmless. `Segmented` does the same for the icon picker's two kinds.
7. **`chore:` rows written once.** Onboarding's and migrate's `group.tsx` and `Progress` are the same code in two sets of colours: `features/migrate/things.tsx` has them, and `migrate.css` sets the shared tokens in place of `--fg-faint`, `--group` and `--hairline`. `ListRow` for the Library and downloads.
8. **`chore:` the theme picker's buttons.** Decision 4.
9. **`chore:` the rule and its check.** Decision 5, with fixtures that show each form failing, and the list of what stands alone.

**What stands alone,** the list stage 9 starts from:

- **Fields:** the omnibox and the find bar (completion, a palette of their own), and a row renamed in place.
- **Copies of the platform's:** Windows' caption buttons, and Settings' pop-up buttons, previews, pressed rows, sidebar items and shortcut recorder.
- **Direct manipulation:** the theme picker's pad, sliders, dial and presets, and the media player's position.
- **Rows that hold buttons,** which a `<button>` can't: the sidebar's, the Library's, downloads' and the address field.
- **The icon picker's grid:** many cells, each of which would carry a tooltip and a measuring effect as a `Button`.

If a stage finds that one of these fits a shared control after all, move it and shorten the list.

## Verification

- **Each commit:** `bun run check && bun run test:ts && bun run format`, judged by exit code.
- **Tests added:** class merging, the tokens the design page shows, Escape in a search field, and the check's fixtures.
- **Sidebar rows are in stages 3 and 4,** so rendering 200 tabs may change. Ask to run `bun run test:perf` before and after, and `bun run test:e2e` once at the end.
- **Windows:** the renderer is one build, but its styles there can't be seen on this Mac. Say so unless it is tried on the Windows laptop.

What the user should try, on `wren://design` and then in the app:

1. Faint text on a pale space, a deep one and a dark one, and with Increase Contrast on.
2. Escape in the icon picker with a search typed: it clears, and a second closes it. The same in the Library, the folder menu and Settings.
3. Arrow keys in onboarding, on `wren://migrate` and in the theme picker's appearances.
4. The close and mute buttons on a tab's row, downloads' rows, and the update card.
5. The theme picker over a light and a dark theme, Cancel and Save among it.
