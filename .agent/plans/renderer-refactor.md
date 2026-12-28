# Renderer refactor: one owner for each thing

## Progress and current state

- **Status:** approved by the user on 28 December 2026. Not started, and no code has changed. The second of two plans, after [renderer-layout.md](renderer-layout.md), whose folders and paths this one uses from stage 2 on.
- **Written against:** `957765a3`. Line numbers are that commit's, with the paths of that commit.
- **Order of work:** the baseline, stage 1 here, the whole layout plan, then stages 2 to 7.
- **Next step:** ask the user before running `bun run test:e2e` and `bun run test:perf` for the baseline, as both open Wren. Write the results under Verification, then start stage 1. Check with the user again before the layout plan moves any file.

## Goal and non-goals

The user asked for good quality, well-architected, maintainable and future-proof code, inside the files and not only in where they are. Future-proof means one clear owner for each thing, not layers nobody needs yet.

The renderer works and is mostly well made. What makes it hard to change is that some things have no single owner: a value the app keeps has a copy in each caller, rules are written inside what draws them, and one file has several jobs. Afterwards each value, rule and DOM mark has one owner, and the rules are plain functions with tests. But for the fixes in stage 1, **nothing a person can see changes.** Every stage ends in a working app, so the work can stop after any. Stages 1 to 4 and the layout matter most.

**Leave alone,** as each is complex because its behaviour is: `space-slide`, `space-swipe`, `item-landing`, `arrival`, the geometry in `folding`, `genie`, `bend`, `split-drop-frame`, the canvas's three motion hooks, `TabsStore`, `PinsStore`, `useAdBlock`, the props of `Button`, `Dialog` and `TabSlot`, `downloads/shelf`, `UnitRow`'s comparison, and state set during a render on purpose (`keys.ts`, `folding.tsx`, `moving.ts`). Don't merge the three address bars, the three kinds of drag, `Menu` with `PopoverMenu`, or onboarding's groups with `wren://migrate`'s: they only look alike.

Out of scope: `pages/game/`, pages in tabs' relay, and generating the settings' defaults from `src/main/db/settings.rs`.

## Read first

- `AGENTS.md`, [src/renderer/README.md](../../src/renderer/README.md), [.agent/traps.md](../traps.md), and [src/main/features/sidebar/README.md](../../src/main/features/sidebar/README.md) for stage 4.
- `scripts/check/compiler.ts`: no file it covers may read or write a ref as it renders.
- On this Mac alone, `.agent/local/renderer-inspection/` has the five inspections in full, with line numbers, seams and who reads what, and `import-rule.py`, which tries the import rule on the paths of `957765a3`. **Where they and this plan differ, this plan is right.** Read the one for a stage before starting it: `1-sidebar` for 4, `2-state` for 2 and 3, `3-controls` for 5a, `4-window` for 6, `5-features` for 5b, 5c and 7.

## Settled with the user

- **The baseline and the last run** of `test:e2e` and `test:perf` are approved in principle. Ask right before each.
- **The import rule in 3d** is adopted, in the words given there.
- **A folded folder's menu searches both titles,** the live one it shows and the kept one (fix 11).
- **Boosts go from the interface.** Their name in the analytics of `src/main/` stays.
- **Bugs are fixed in commits of their own,** apart from moves and refactors.

## Stages

Each lettered item is one commit, or more where it has several parts. **Tests come first:** where an item names a test, write it against today's code, then move the code. In files a stage touches, trim comments that repeat the code, and leave other files' comments alone.

### 1. Fixes, one commit each, before any file moves

All were found by reading, and none has been reproduced. Reproduce each first where that is possible, and tell the user which could not be. Those marked * were also checked against the code by the plan's author.

1. **Return starts the import early.\*** `useAnswerKeys` (`components/ui/answer-keys.ts:17`) listens on the window and ignores `defaultPrevented`, so Return in onboarding's extensions dialog also presses Import behind it. ⌘. goes back in the same way. Return at once if the event was handled, then check that Return still works on the icon and colour steps.
2. **The window's drag regions return in the middle of a drag.\*** `space-reorder.ts:191` runs `cancel` as the spaces drawn change, which deletes `data-reordering` though a tab's drag holds it (`drag-hold.ts:47`). Give the flag one owner that counts who holds it. It needs so many spaces that some show as dots.
3. **Folded pins unfold.\*** `tab-list.tsx:51` keeps what is folded in a page that goes once the window is two spaces away. Keep it above the pages.
4. **A folder's row that stays goes early.\*** In `folding.tsx:97`, two folders opened within 260 ms share the first one's timer, as the effect depends on one boolean.
5. **Settings' search can't find Favourites per Row.\*** It is missing from `pane-list.tsx:61`. 5a stops this happening again.
6. **A failed drop of a link says nothing.\*** `addAll` (`item-drop.ts:44`) swallows it. Use `logFailure`.
7. **A peek that can't become a tab stays grown,\*** its buttons dead. `peek.tsx:154` only logs it, and `peeks::expand` can fail.
8. **The Library counts a section nobody opened.** `library.tsx:95` records the last section before the effect at 118 goes to the one asked for.
9. **One icon that fails hides the next.\*** `migrate/source-icon.tsx:24` and `profile-avatar.tsx:10` still say it failed when the source changes. Keep the address that failed.
10. **An omnibox closed as it is being prepared opens anyway\*** (`omnibox/shown.ts:62`).
11. **A folder's menu can't find a tab by the title it shows\*** (`folder-menu.tsx:47`). Search the live title too.

### 2. One owner for each value the app keeps

- **2a.** `stores/app-value.ts`: `kept(initial, same?)` holds a value, `appValue({ ask, listen?, initial, same?, failed? })` fills one through `follow` and never stops, and `useKept(value, select?)` reads it. A fallback is a `catch` in `ask`, and a value with no app is `initial`, so neither is an option. Test: a message before the answer wins, a failed read keeps `initial`, one subscription for all readers, equal values tell nobody, nothing is asked with no app. Move `media`, which must go on listening from import, and `shortcuts`.
- **2b.** Move the single values in `stores/window`, `browser`, `downloads`, `find`, and `recovery-notice`. Keep `noBrowserYet` as `failed` where it is passed today, and `sameMarks` as `same`. `useMaximized` no longer needs its first value from `<html>`. With no app, `useWindowActive` goes by the page's own focus.
  - **Not on `appValue`:** `update`, whose first answer says once whether to play the sweep (`take_sweep`), and which `follow` would drop if a message came first. The downloads' history, which messages patch. `top-colour`, by tab. The first two use `kept` with their own wiring.
  - The default browser's state stays with each caller: shared, the Library's card would be there at once instead of coming in.
- **2c.** The settings become one store of `{ values, status }`, with one `DEFAULT_SETTINGS`. The defaults are written twice in the renderer today: in `useSettings`, and as the fallbacks of `useWindowSetting`'s callers. Keep "not said yet" apart from "could not be read", which the Settings window opens on. An answer to an older `update` must not undo a newer one, as a slider sends many.
- **2d.** Spaces and profiles become one store each, of `{ list, failed }` with `reload`. `spaces.onChanged` is sent when a profile is made or deleted too, and when Chromium says the profiles changed, so both follow it. Whether a rename is said that way is not verified: read again after one, as today. A later read that fails keeps the list. `moveSpace` becomes a call on the store.

### 3. One subject for each store

- **3a.** `browser` keeps the tabs. The side panel, marks, site, extensions, toast and permission prompt go to `stores/page.ts`. `useSidePanel` stays closed while the window has no tabs. One helper reads a context or throws, in place of 21 copies.
- **3b.** Split what else holds two things:
  - `window`: values stay, its theming to `features/window/theme.ts`, `use-system-scheme` and `use-show-window` to `hooks/`
  - `media`: the rules for cards, with their tests, to `features/media/cards.ts`
  - `settings`: option lists and the quit warning to `pages/settings/`
  - `shortcuts`: the list of commands to `pages/settings/panes/shortcuts/`, with the `include_str!` in `src/main/features/shortcuts/commands.rs`
  - `library`: `useAdBlock` to `features/library/`, and delete Boosts, which nothing can open
- **3c.** Split `space.tsx`, whose context has 14 fields and is new at each render.
  - `stores/space-look.ts`: the `Space` type and how one is made to be drawn, the default icons from `space-icon.tsx`, and a `draftSpace(theme)` that onboarding and the design page each write out today.
  - `stores/window-space.ts`: the space or profile the window is on, which is all `PinsProvider` needs. It needs whether the window is a Mini Wren as a value, not a prop.
  - `features/space/space-provider.tsx`: five contexts, for the space shown, switching, the slide, the theme being picked, and the space being made. `new-space`, `space-slide` and `space-blend` move beside it.
  - Replace `Tab` with the fields its four users need of `BrowserTab`. Test which space is shown first. The space's objects and the functions in each context must stay the same between renders, or splitting gains nothing: `folder-menu.tsx` reads only whether the content slides, and draws again for all 14 fields today.
- **3d.** The import rule, in a commit of its own, enforced in `scripts/check/boundary-rules.ts` with fixtures:

> **Imports go one way: `pages/`, `features/`, `components/`, `stores/`, `hooks/`, then `ipc/` and `utils/`.** Each may import from any after it. A store that imports a feature can't be read without it, and the two end up in a cycle. Features may import each other, `ipc/` and `utils/` may too, and a page never imports another page.

`perf/` and `e2e/` are outside it: pages mount them, and the stores call `perf/measure.ts` to be timed.

### 4. The sidebar

- **4a.** Split `drag/item-drag.ts`: `item.ts` (what an item is, `dropSpace`, and every DOM mark of one), `drag-data.ts` (what a drag carries) and the hooks. `NESTED_INDENT` and the gaps go to `rows/metrics.ts`, as `item-landing`, which is pure, loads React for them. Test `draggedIn` first: another window's drag, off the record against kept, an address.
- **4b.** `rows/holdouts.ts` takes the holdouts' rules from `folding.tsx`. Test `nextHoldout`.
- **4c.** Give `e2e/` marks for the heading and the favourites, which `zones()` (`e2e/dragging.ts:445`) finds by their place in the page. Before 4d, which moves both.
- **4d.** Split `sidebar.tsx`: `spaces/strip-pages.ts` (pure, tested), `spaces/space-strip.tsx`, `space-content.tsx`, `toolbar.tsx`, `footer.tsx`, and a hook, `useListCover`, with the hairline in `list-edge.tsx`. It is a hook because its mask and values are used all over the sidebar. The observer of the width (`pitch`) and `useShelf` stay in `sidebar.tsx`. Keep the pages' keys and order, or a list scrolls back to its top. Keep the element round the Library button, which the downloads scenario hovers. Pass the Library as one prop, not five.

### 5. Settings, the omnibox and the Library

- **5a.** Each settings pane exports its own entries for search, beside its rows, with a test that each row has one. Settings' two search fields become one, but for the clear button only one of them hides.
- **5b.** Split `useOmniboxField`, 245 lines with five jobs: `field-state.ts` (pure, tested first) and `use-suggestions.ts`. The hook then compiles: `field.ts:92` is not needed, and `:94` must not write a ref in a render. The rules that close the omnibox as a dialog comes or the space changes, and drawing it, move there from the pages that write them out. Keep `done` there, not `hide`. The palette's colours, which the find bar and tab switcher use, go to a stylesheet in `components/ui/`.
- **5c.** `library.tsx`: sections read the stores instead of taking 20 props. Then `rail.tsx`, `search.tsx` and `makes-way.tsx`. `Loading` goes to `components/ui/`, as onboarding uses it.

### 6. The tab view and the window

- **6a.** `tab-view/slots.ts`: which tabs show, where, and behind what (`tab-view.tsx:136`), as a pure function with tests, and `peek/places.ts`. `TabSlot` is memoised, so its props must stay the same objects. `view-area` and `tab-view` each work out the tab laid out, and must: only the second counts a peek that has just closed.
- **6b.** `tab-view/slot-dom.ts` owns what the peek and the canvas read of a slot's DOM. `useClosePicture` moves from `peek/` to `tab-view/`, and its `WeakMap` stays one.
- **6c.** `useCanvas` compiles, which the `useMemo` at `canvas.ts:101` prevents, and `onHeld` stays the same function. Count renders before and after.
- **6d.** `features/mini-wren/` takes the toolbar from `pages/ui/mini-wren.tsx:131`, and `window/native-buttons.ts` its placing of the buttons. `features/window/` takes the top bar's geometry from `browser-window.tsx:93`, and the settings `app.tsx` gathers. The other props of `browser-window` stay as they are.
- **6e.** `page-info.tsx` splits into its button, its content and `extension-button.tsx`. `sideAt` in `split-drop.tsx` becomes pure, with a test. `Exit`, `Move` and `Resize` go to `canvas/layout.ts`, which ends a cycle of types.

### 7. What is written more than once

- **7a.** `hooks/use-opening.ts`: a dialog or popover made afresh each time it opens, written seven times today (search for `serial`). The value must stay set as it closes, for its exit.
- **7b.** `value-keys.ts` for the theme picker's two sliders, one rubber band for `space-swipe` and `space-reorder`, which differ only in numbers, one `clamp`, and one test of whether two lists are equal.
- **7c.** `features/migrate/summary.ts` and `pages/onboarding/flow.ts`: pure rules out of a hook and a page, tested first. Onboarding's default browser step uses `useDefaultBrowser`, keeping what it shows before the app answers.
- **7d.** `e2e/`: waiting and the run's spaces in files of their own, and its dead code gone. `ButtonGroup`'s unused plain look and `safe-triangle`'s debug drawing go too.
- **7e.** Every file still on the compiler check's list, one commit each, until the list is empty.

**Small faults to mend when a stage touches the file:** Settings' list may scroll back to the chosen pane at any redraw, as its effect depends on `children` (`settings/sidebar.tsx:17`). `loadBangs` never tries again after a failure. The icon picker's category names are not in `src/strings/en/`. `pages/migrate/profiles.tsx:76` writes "Wren" and "Profile" by hand. `LastFrame` in `tab-slot.tsx` reads a picture's size after closing it.

## Verification

- **Each commit:** `bun run check && bun run test:ts && bun run format`, with exit codes, and `bun run test:cargo` if `src/main/` changed.
- **Baseline and end:** results go here. Every budget holds, and work per update and dropped frames are no worse than the baseline beyond the spread between runs. **Baseline: not run yet.**
- **Structure:** offer the user a review by another model after stage 3 and after stage 6.
- **The user tries,** where only stage 1's fixes should show:
  - After 2: change settings with two windows open, drag the Window Radius Offset slider, and make a profile in the New Space form, then find it in the Library.
  - After 3: switch spaces by press, swipe and menu. Pick a theme and cancel. Make a space and cancel.
  - After 4: drag tabs, folders and favourites, within a space and to another. Come back to a scrolled list. Swipe to the Library.
  - After 5: type fast in the omnibox and press Return, use a keyword and a bang, search Settings for each pane.
  - After 6: open, expand, split and close a peek. Resize and move pages in a stack. Open each kind of Mini Wren.
  - After 7: open, cancel and reopen each dialog. Go through onboarding and `wren://migrate`.
