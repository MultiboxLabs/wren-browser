# Windows parity cleanup

## Progress and current state

- **Status.** completed (Stages 1 to 9)
- **Completed commits.**
  - `715e18cd` `fix: gate windows-only context menu code and drop dead macos menu helpers` (macOS warnings gone; dead `show_download_menu`, `show_permission_menu` and `show_site_menu` removed)
  - `eb05cc20` `chore: split context menus into a file per platform` (`ipc/context_menu/{mod,macos,windows}.rs`, `shortcuts/labels.rs`). This was an interim step. Stage 3 moves the code into `platform/` and deletes `ipc/context_menu/` and `shortcuts/labels.rs`.
  - Stage 1, `chore: make clippy warnings fail bun run check`. Proof: `bun run check`, `bun run test:cargo` and `bun run format` exit 0 on macOS; `bun run check` and `bun run test:cargo` exit 0 on Windows, with no Windows-only warnings to fix.
  - Stage 2, `chore: say how rules change and where code for one platform goes`. Docs only. Proof: `bun run check` and `bun run format` exit 0.
  - Stage 3, `chore: show context menus through a platform interface`. Proof: `bun run check`, `bun run test:cargo` and `bun run format` exit 0 on macOS; `bun run check` and `bun run test:cargo` exit 0 on Windows. Not yet seen running on either platform (user checks in Verification).
  - Stage 4, `chore: split the main menu into a folder by what its files do` (a pure move: the same functions and IDs) and `feat: show the main menu itself as the windows popup, with exit`. Proof: `bun run check`, `bun run test:cargo`, `bun run test:ts` and `bun run format` exit 0 on macOS; `bun run check` and `bun run test:cargo` exit 0 on Windows. Not yet seen running.
  - Stage 5 (part), `chore: share the maximise watchers and write platform fallbacks as items`. Proof: `bun run check`, `bun run test:cargo` and `bun run format` exit 0 on macOS; `bun run check` and `bun run test:cargo` exit 0 on Windows. What it did:
    - `ipc::watch_maximize` is the one maximise watcher, for page windows and browser windows.
    - `is_maximized` and `watch_maximized` became `is_windows_maximized` and `watch_windows_maximized`, with their fallback once in `platform/window.rs`; the macOS placeholders are gone.
    - Every single-platform hook's fallback in `platform/` (`set_macos_buttons`, the `*_windows_*` window calls, `macos_open_full_disk_access`, `macos_app_preferences`) is two items under `#[cfg]`, not a `#[cfg]` inside its body.
    - `platform::home_dir` and `platform::macos_read_property_list` are read only by macOS's Safari importer (`import/engines/safari`, macOS-only), so they are gated once in `platform/` with no fallback; their `allow`s and Windows' unused `home_dir` are gone.
    - `menus/download.rs` labels Show in Finder with `platform::SHOW_IN_FILE_MANAGER`, as `menus/` has no `#[cfg]`.
    - `pages/mod.rs`'s glass choice uses `cfg!(target_os = "macos")`: `pages/` may not use `platform/`, so a platform constant (the plan's first idea) would break that rule. Both branches compile everywhere, as rule 2 allows.
    - `windows/open_urls.rs` has one test per platform and one shared.
  - Stage 5 (part), `chore: check that a platform's cfg stays off function bodies`: rule 2 reworded as approved, with its check. Proof: `bun run check` exits 0 on both platforms.
  - Stage 5 (part), `chore: keep the fixed-width window size on macOS alone`: only macOS's Settings window uses `WindowSize::FixedWidth`, so the variant is macOS's and Windows' unused handling of it is gone, with its `allow`. Proof: `bun run check` and `bun run test:cargo` exit 0 on both platforms.
  - Stage 5 (rest): `chore: split the windows window module by what it does` (`messages.rs` for the window procedures, `backdrop.rs` for the system backdrop; `mod.rs` 933 to 652 lines) and `chore: gate the windows main by its platform and document held menu commands`. Proof: `bun run check` and `bun run test:cargo` exit 0 on both platforms. `pending_menu_commands` stays in `app/`, with its doc saying who holds, runs and drops the commands.
  - Stage 6, `chore: split the pins into files by what they do`: `list.rs`, `moving.rs` and `closing.rs`, a pure move (the same functions), with callers unchanged through re-exports; `mod.rs` 940 to 608 lines. Proof: `bun run check` and `bun run test:cargo` exit 0 on both platforms, and `bun run test:drags` passed (207 checks).
  - Stage 6b, `chore: give platform one shape: every item on every platform, under one name`. Proof: `bun run check`, `bun run test:cargo` and `bun run format` exit 0 on macOS; `bun run check` and `bun run test:cargo` exit 0 on Windows. As built:
    - The window hooks pass through under one name each, prefix first (`macos_set_buttons`, `windows_is_maximized`, `windows_show_system_menu`…), and each platform's `window/` implements all of them.
    - `WindowSize::FixedWidth` became `Resizable { fixed_width: true }`, which both platforms honour (Windows' handling is back from before `0c1491b6`), and `platform::SETTINGS_WINDOW_SIZE` replaced `settings/window.rs`' `cfg`'d sizes.
    - `home_dir`, `macos_read_property_list`, `macos_app_preferences` and `macos_open_full_disk_access` pass through with no gate or fallback, and Windows answers each (`home_dir` for real). The Safari importer compiles everywhere; it is listed only where Safari is installed.
    - `secrets`' platform type is `BrowserKey` on both. The facts moved: `QUITS_WITH_LAST_WINDOW`, `HAS_NATIVE_WINDOW_BUTTONS` and `SETTINGS_WINDOW_SIZE` to `window.rs`, `SHOW_IN_FILE_MANAGER` to `files.rs`, `HAS_QUIT_WARNING` and `HAS_MAIN_MENU` to `system.rs`.
    - Windows' seven stand-ins say "none here yet" and point at `WINDOWS_CHECKLIST.md`, which already lists each. The three `allow`s are `expect(dead_code, reason = …)`.
    - `open_urls` tests its own rule (`sender_named`) everywhere, and each platform's `apps.rs` tests its `from_sender`.
    - The check replaced Stage 5's: no platform `cfg` outside `platform/`'s folders but `main.rs` and `lib.rs`, and none in an interface file but the `expect` form. `src/main/README.md`'s "Code for one platform" and `platform/README.md` say the one rule.
  - Stage 7, `chore: ask the platform in one place and log failed page calls in the renderer`. Proof: `bun run check`, `bun run test:ts` and `bun run format` exit 0 on macOS (renderer code, the same on both). As built:
    - `utils/platform.ts` reads the platform once (`currentPlatform`) and answers `isMac` and `hasNativeWindowButtons`, each taking a platform for tests; its test moved from `state/window.test.ts`. The four direct `dataset.platform` reads use `isMac`.
    - The survey's "eight" `.catch(() => {})` were the Windows commits' alone: the renderer had 55. The 50 on page calls, in 30 files, now pass `logFailure` (`utils/log.ts`). Five stay, as no page call: an animation's `finished`, an image's `decode()`, `ipc/tab-page.ts`' connection attempt, and the perf and E2E harnesses' waits and clean-up.
    - `WindowsCaptionBar` moved to `components/window-caption.tsx`.
  - `bun run test:e2e --scenario downloads` passed (3 checks) on a build after Stage 5's first commit. It covers the download list, indicator and shelf, not the download's menu, which stays a user check.
- **Rules the tree still breaks.** None known. `bun run check` enforces the new ones: clippy warnings fail; each `ipc/` file has its renderer pair; layers use only `State`, `strings`, `channel` and `main_thread` of the core, and only the main menu's popup calls `app::commands::menu_command`; no platform `cfg` outside `platform/`'s folders but the entry points.
- **Settled decisions.**
  1. **Context menus are a `platform/` interface.** It is implemented with Wren Runtime's context menus on every platform except Windows, which uses our own Fluent engine. Whatever needs `State` (owner window, look, keys, Mini Wren item, what a choice does) stays outside `platform/` and is passed in. This fits the purpose of the rule that `platform/` never uses Wren Runtime, though not its current wording. Stage 2 rewords the rule to say what it means: `platform/` holds what differs by platform; parts call Wren Runtime directly where it does the same on every platform; where a platform replaces Wren Runtime's version, the interface goes in `platform/` and the other platforms' implementations call Wren Runtime.
  2. **The CSS split is in this plan** (Stage 8). It changes no look: both platforms must render as before.
  3. **The scope is every cleanup found,** in the Windows parity commits and in the wider survey below.
  4. **Rules are changed, never broken or carved out.** Hard rules never bend. A structure rule that blocks a design serving its purpose better gets reworded with the user's approval, in the same commit as the code and its check. No allowlists or "allowed here" comments (Stage 2, item 0).
  5. **Decision 1: A.** Windows-only code is checked on the Windows laptop over `rex` before its commit (how to reach it: `.agent/local/notes.md`).
  6. **Decision 2: B, for good.** The Windows popup (behind the Wren Menu button) walks `main_menu()`'s tree. No Wren Runtime proposal: everything the popup needs (labels, enabled state, running Chromium's commands) is reachable from Wren Browser. The cost is that we keep our own labels for the Chromium commands it lists.
  7. **Decision 3: the popup lives entirely in `menus/`.** `ipc/menu.rs` only starts it, through `menus::main_menu::show_popup`. `menus/main_menu/popup.rs` builds, shows and handles it, and an APP choice enters the core through `app::commands::menu_command`. That's a permanent rule for the core: main-menu commands enter it through Wren Runtime's callback, or through the main menu's popup where there is no menu bar.
  8. **Naming: one main menu, shown two ways.** `menus/main_menu.rs` becomes the folder `menus/main_menu/` (`mod.rs`, `submenus.rs`, `front.rs`, `popup.rs`). "App menu" means only macOS's app menu, the menu bar's first menu (Apple's term, `strings.menus.app`). The Windows one is "the main menu's popup" in code. Its button keeps its on-screen label, "Wren Menu".
  9. **Decision 4: A.** "Exit" on Windows.
  10. **Decision 5: A.** The Fluent engine stays in this repo: it is Wren Browser's own.
- **Next step.** None: the plan is complete. What only the user can check is listed under Verification, "Left to the user".
- **Stage 8, `chore: split settings, menu and switch styles into a file per platform`,** approved by the user after their look and committed. `settings.css`, `menu.css` and `switch.css` each hold only what both platforms share; `<name>.mac.css` and `<name>.windows.css` hold the rest, imported after it in `index.css`. A macOS rule wraps its platform in `:where()`, and the root's variables use `:root:where([data-platform="mac"])`, so each keeps the specificity it had as a shared rule; Windows' rules keep their selectors. Declarations Windows only had to undo the old shared rules went. More Settings' button lost `settings-group` (its macOS capsule is now `settings-more-button`'s own), so Windows' card rules name `.settings-group` with no `div.` and the trap is reworded. The high-contrast colours moved with macOS's scheme colours, after them, as only macOS's lose to them. `switch.css`' defaults for neither platform (30×18) went. Proof of no change: a harness (session scratchpad, not kept) renders Settings' eight panes and an open menu, and the onboarding, browser and migrate pages, under Vite in headless Chromium, as macOS and Windows, light and dark: 48 captures. Every element's computed style matches the original, but `--settings-group-shadow`, now unset on Windows, which never read it. Every screenshot is identical, but the browser page's dashed Favourites edge, which flickers by 2/255 along one row between runs of the original too. Not covered: hover, pressed and focus states, and high contrast.
- **Settled (Stage 6b).** The user approved one organisation rule for `platform/` (below), which also settles Stage 5's last question: Windows' stand-ins become honest "none here" answers, listed as gaps in `WINDOWS_CHECKLIST.md`, and their `allow(dead_code)`s become `expect(dead_code, reason = …)`, which fails once Windows builds those types.
- **Settled (Stage 5).** The user approved rewording rule 2 of "Code for one platform" to a platform's `#[cfg]` (`target_os`, `target_family`, `target_vendor`, `unix`, `windows`). A build's `cfg` (`debug_assertions`, `test`) compiles on every machine and may go anywhere, so `pages/`' dev-server `cfg`s stay. The check landed with the rewording.
- **Windows checks.** `.agent/local/notes.md` (gitignored) says how to reach the Windows laptop, and `.agent/local/win.sh` syncs this Mac's commits there as git bundles (`sync`, or `sync --wip` to check before committing) and runs checks there (`run`). Use your own Rex session on the laptop, as the notes say.
- **Resuming after compaction.**
  - Read `AGENTS.md`, `.agent/workflow.md` and this plan in full first. Then `.agent/local/notes.md`, if present.
  - Commits: a subject line alone (`fix:`, `feat:` or `chore:` and a lowercase summary), on `main`. Others edit this checkout too, so stage your own files by path, from the repo root, after `git branch --show-current` and `git diff --stat`.
  - Running checks on the Windows laptop over `rex` is approved for this plan. Launching `Wren.app` or `Wren.exe` on screen is not: the user checks the UI. Ask before `test:e2e` or `test:drags`, and run `test:drags` at most once per change.
  - Update this section and each stage's proof level as work lands.

## Goal and non-goals

Wren's main process and renderer should follow their READMEs with no exceptions left over, and the checks should stop the same mistakes from coming back.

What the four Windows parity commits (`63b804fb`, `bf5ae061`, `ff93b476`, `5640bab2`) left:

- **`ipc/context_menu/`** routes every context menu. It has no page call and no `src/renderer/ipc/` pair, and holds a part's logic. Its Windows half repeats `menus/page.rs`'s Mini Wren link rule (`LINK_OPEN_ITEMS`, where the item goes).
- **`State::context_menu` (`OpenContextMenu`)** repeats what `platform/windows/context_menu` already does: its `show` closes the menu that is open and calls that menu's `done(None)`.
- **`app/callbacks.rs`** hands Chromium's page menu to `ipc/`, instead of handing off what was chosen itself as `menus/README.md` says.
- **`menus/app_menu.rs`** (310 lines), the Windows popup behind the Wren Menu button, is a second, hand-ordered copy of the main menu. Its `app_menu()` also shares a name with `main_menu.rs`'s private `app_menu()`, which is macOS's app menu (About, Settings, Quit). It has its own `"chromium:<slug>"` ↔ `ChromiumCommand` table (33 entries) and about 40 labels of its own (`strings.menus.appMenu`).
- **`ipc/menu.rs`** calls up into the core through `app::run_menu_command`, and decodes `chromium:` IDs that the context menu code decodes again.
- **`platform/context_menu.rs`** puts `#[cfg_attr(..., allow(dead_code))]` and a fallback that does nothing on every item of an interface only Windows code calls. `platform/mod.rs` adds `allow(unused_imports)` on top.
- **The maximise watchers** are wired up twice (`ipc/window.rs` `handle_page_window`, `windows/open.rs`). macOS got the placeholders `is_maximized` (always `false`) and `watch_maximized` (does nothing) instead of the `windows_*` prefix the other Windows-only window calls use.
- **`platform/windows/window/mod.rs`** is at 938 lines.
- **In the renderer:**
  - `isMac()` (`utils/platform.ts`) and `hasNativeWindowButtons()` (`state/window.ts`) both ask whether this is macOS, and five more files read `dataset.platform` directly.
  - Eight `.catch(() => {})` hide failed page calls.
  - `WindowsCaptionBar` sits inside `pages/ui/app.tsx`.
  - Settings' Windows look is 72 `:root[data-platform="windows"]` overrides on top of macOS rules in `settings.css`, plus 19 in `menu.css` and 11 in `switch.css`. That has already caused one bug (a trap entry in `.agent/traps.md`).
- **"Quit Wren"** on Windows, where Windows apps say "Exit".

What the wider survey found, from before those commits:

- **`pins/mod.rs`** is at 940 lines, and the rule is to split before 1,000.
- **`allow(dead_code)` or `allow(unused_imports)` because callers are gated** in `platform/updater.rs` (2), `paths.rs`, `keyboard.rs`, `property_list.rs`, `window.rs` (`WindowSize::FixedWidth`) and `platform/mod.rs` (2). `menus/mod.rs` and `menus/page.rs` have more, which Stage 3 removes.
- **`#[cfg]` inside function bodies:**
  - `pages/mod.rs` `web_view`: the glass choice.
  - `windows/open_urls.rs`: one test with a block for each platform.
  - `menus/download.rs`: the Show in Finder or Show in Explorer label.
- Checked and clean, by rough measures: no `ipc/` handler writes to the database or counts analytics. `import/run.rs` (824 lines) and `tabs/mod.rs` (784) are under the limit.

What let it through:

1. `bun run check` runs `cargo clippy --all-targets` without `-D warnings`. It exits 0 with warnings, so CI passed while printing them.
2. `scripts/check-boundaries.ts` checks neither `ipc/`'s pairing rule nor which parts of `app/` a layer may use, nor `cfg` inside function bodies.
3. No rule says where Wren behaviour for one platform goes. The `platform/` fallback rule invites placeholders and `allow(dead_code)`.
4. Plans never say where new code lands. When the Windows chrome plan's Decision 3 changed from Wren Runtime's menus to a custom engine, nothing re-checked placement.
5. Iterative (styling) mode reviews the look, not the structure, but one of its rounds added about 5,000 lines of main-process code.
6. The `writing` skill has no Windows wording.
7. Nothing says how platform styles are laid out in CSS.

Non-goals:

- Changing how anything looks or behaves on either platform, apart from Decision 2's popup, Decision 4's wording and the one behaviour change in Stage 3.
- Linux. But Windows-only code moves to `cfg(target_os = "windows")`, and the context menu interface's Wren Runtime implementation is written so a Linux build could reuse it.

## Read first

- `src/main/README.md`, `src/main/{ipc,menus,platform}/README.md`, `src/renderer/README.md`: layers, call direction, layer rules, renderer rules.
- `scripts/check-boundaries.ts`: what is enforced today (platform crates, `db/` `pages/` `platform/` isolation, `menus/` never calls `ipc/`, IPC names).
- `src/main/ipc/context_menu/{mod,macos,windows}.rs`: the router after `eb05cc20`.
- `src/main/menus/{mod.rs, page.rs, app_menu.rs, main_menu.rs}`: native menus, the page menu's link rule, the Windows popup (`app_menu.rs`) and the main menu (`main_menu.rs`, 729 lines).
- `src/main/platform/context_menu.rs`, `src/main/platform/windows/context_menu/{mod,input,layout,popup,render,theme}.rs`: the Windows popup and its session (`ACTIVE`; `show` calls `finish_session(None, true)` first, which runs the replaced menu's `done(None)`).
- `src/main/shortcuts/labels.rs`: Windows key labels ("Ctrl+T").
- `src/main/app/{callbacks.rs, commands.rs, mod.rs}`: `context_menu`, `ChangeKind::ContextMenu`, `menu_command`, `run_menu_command`, `pending_menu_commands`.
- `.wren/runtime/include/WrenContextMenus.h` (one context menu open app-wide; `Wren_ShowContextMenu` is native on both platforms; an app may draw Chromium's menu itself with `Wren_CopyContextMenu`, `Wren_CopyContextMenuIconPNG` and `Wren_RunContextMenuItem`) and `WrenMenus.h` ("Windows has no menu bar. There Wren keeps the menu and its items, and shows nothing.").
- `src/main/pins/mod.rs`: 940 lines; the actions listed in Stage 6.
- `src/renderer/utils/platform.ts`, `src/renderer/state/window.ts`, `src/renderer/components/window-controls.tsx`, `src/renderer/pages/ui/app.tsx`.
- `src/renderer/components/settings/settings.css`, `src/renderer/components/ui/{fluent,menu,switch}.css`.
- `.agent/plans/README.md`, `.agent/workflow.md`, `.agent/traps.md`, `.claude/skills/writing/SKILL.md`.

## Decisions

1. **How Windows-only code gets verified.** This Mac can't compile for Windows: the target isn't installed, and Wren Runtime's Windows release isn't here. CI's `check` and `test` jobs run on `windows-latest`, but only after a push, which only the user does.
   - _A (Settled):_ Before each commit that touches code only Windows compiles, run `bun run check` and `bun run test:cargo` on a Windows machine. Run them on the Windows laptop over `rex`; how to reach it is in `.agent/local/notes.md`.
   - _B:_ Commit locally. The user pushes, and CI's Windows jobs check. A failure means a follow-up `fix:` commit.
   - Either way, the plan records each stage's proof level: checked on Windows, or not yet.

2. **Where the Windows popup's items come from.** Settled: B, for good (settled decision 6). Rejected: asking Wren Runtime for the menu it keeps on Windows (no need, as everything is reachable from Wren Browser), and Wren Runtime's plain native `Wren_ShowContextMenu` (not the Fluent engine).

3. **Where a popup choice runs.** Settled: in `menus/` (settled decision 7). Rejected: moving main-menu dispatch out of `app/` into a part, which would split the core's switchboard for one menu.

4. **"Quit Wren" on Windows.**
   - _A (Settled):_ The popup's Quit item is labelled "Exit" on Windows, from `src/strings/en/` (Stage 4), and the `writing` skill gains Windows wording (Stage 2).
   - _B:_ Keep "Quit Wren" everywhere.

5. **Moving the Fluent engine into Wren Runtime.** Wren Runtime's `Wren_ShowContextMenu` already draws native menus on Windows. If the Fluent engine became how Wren Runtime draws them, the app would keep no Windows menu code at all, and `platform/context_menu` would go.
   - _A (Settled):_ Not in this plan. The engine stays in `platform/windows/context_menu/`. Note it as a possible later move.
   - _B:_ Propose it to Wren Runtime now, and keep the interface from Stage 3 until it ships.

## Where it lands

What each new or moved piece becomes, checked against `src/main/README.md`. Re-check this table whenever a decision changes.

| Piece                                                                                                                                             | Lands in                                                                                                   | Why                                                                                              |
| ------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| Showing a context menu and Chromium's page menu, and following a page menu's changes                                                              | `platform/context_menu.rs` (interface), `platform/macos/context_menu.rs`, `platform/windows/context_menu/` | Settled decision 1. The macOS file is a thin call into Wren Runtime. Windows is our engine       |
| Converting Wren's `MenuItem`s and Chromium's items into Fluent entries, glyphs, separators, Ctrl+ key labels, the cursor anchor, the open session | `platform/windows/context_menu/` (a new `entries.rs` and `keys.rs`)                                        | They are how Windows draws a menu. `shortcuts/labels.rs` goes                                    |
| Which Chromium menu is open, for `changed`                                                                                                        | The Windows engine's session, keyed by the `ContextMenu` it shows                                          | The engine already keeps the one session. `State::context_menu` and `OpenContextMenu` go         |
| What a menu lists: the page menu with Mini Wren, an item's, a download's, page info's, the main menu and its popup                                | `menus/`, with no `cfg`                                                                                    | `menus/` lists. The Mini Wren link rule exists once, in `menus/page.rs`                          |
| The window that owns a menu, its look, the shortcut list                                                                                          | Found by the caller (`ipc/` handler or `app/callbacks.rs`) and passed in                                   | `platform/` calls no part                                                                        |
| What a page menu's choice does (Mini Wren)                                                                                                        | `app/callbacks.rs`                                                                                         | `menus/README.md`: app/ hands off a page menu's choice. Restores the code from before `bf5ae061` |
| Showing the main menu's popup and handling its choice                                                                                             | `menus/main_menu/popup.rs` (`show_popup`), which hands an APP choice to `app::commands::menu_command`      | The popup is the main menu. `ipc/menu.rs` only starts it. Main-menu commands are the core's      |
| The maximise watchers                                                                                                                             | One helper in `ipc/window.rs`                                                                              | What a page is told is `ipc/`'s                                                                  |
| The glass choice in `pages/mod.rs`                                                                                                                | `cfg!(target_os = "macos")` where it is                                                                    | `pages/` may not use `platform/`, and both branches compile everywhere (Stage 5, as built)       |
| `pins/mod.rs`'s actions                                                                                                                           | `pins/` submodules (Stage 6)                                                                               | Part rule 2: a part grows into a folder of files by what they do                                 |
| `WindowsCaptionBar`                                                                                                                               | `src/renderer/components/window-caption.tsx`                                                               | A component, not a page                                                                          |
| Asking which platform this is                                                                                                                     | `src/renderer/utils/platform.ts`                                                                           | Its comment already claims the job                                                               |
| Platform styles                                                                                                                                   | `<component>.css` (shared), `<component>.mac.css`, `<component>.windows.css`                               | Each file holds one platform's rules, so no rule has to beat another platform's (Stage 8)        |

## Stages

Each stage is one or more commits, each passing the checks in Verification. Every check rule in `check-boundaries.ts` lands with the stage that makes the tree pass it.

### Stage 1: Make warnings fail

1. In `package.json`'s `check`, run `cargo clippy --all-targets -- -D warnings`. CI runs `bun run check`, so it picks this up. Drop the separate `cargo check` if clippy covers it.
2. Proof: `bun run check` exits 0 on macOS today, since clippy shows no warnings. Check Windows per Decision 1. Any Windows-only warning it turns up is fixed in this stage.
3. **Done.** Checked and unit-tested on macOS and Windows; Windows had no warnings either. `AGENTS.md` and `docs/development.md` describe the new check.

### Stage 2: The guidelines

Write these first, so the stages after them follow them.

0. **`AGENTS.md`, how rules change.** Add a short section:
   - Two kinds of rule. _Hard rules_ (the existing list) never bend. _Structure rules_ (the READMEs: layers, call direction, layout, renderer conventions) can change.
   - Every structure rule says why. Add the reason where a README rule lacks one.
   - When a structure rule blocks a design that serves its reason better, propose new wording to the user. On approval, change the README, and the check in `check-boundaries.ts` if there is one, in the same commit as the code.
   - No exceptions in code: no allowlists in the checks, and no "allowed here because" comments. A case that needs a carve-out rewords the rule to cover it.
   - Never break a rule silently.
   - Mirror the same lines in `.agent/workflow.md` under "Refactoring and spotted issues", so plans raise rule changes as decisions.

1. **`src/main/README.md`**:
   - New section, "Code for one platform":
     - Split by file, not by line. A part or layer with code for one platform puts it in its own file (`<name>/macos.rs`, `<name>/windows.rs`), behind one `#[cfg]` on its `mod` line, re-exporting one interface.
     - `#[cfg]` goes on items (a `mod`, a `use`, a `const`, a struct field), never on blocks or statements inside a function body. Tests follow the same rule: one test per platform.
     - No placeholders and no `allow(dead_code)` only to quiet a platform's build.
     - Windows-only code uses `cfg(target_os = "windows")`, not `not(target_os = "macos")`.
   - Reword "Wren Runtime is not a layer" to state its purpose: `platform/` holds what differs by platform. Where Wren Runtime does something the same way on every platform, parts call it directly. Where a platform replaces Wren Runtime's version with its own, as Windows does with context menus, the interface goes in `platform/`, and the other platforms' implementations call Wren Runtime.
   - In "Rules for the core": main-menu commands enter the core through Wren Runtime's callback, or through the main menu's popup (`menus/main_menu/popup.rs`) on a platform with no menu bar. In "Which way calls go": `menus/main_menu/popup.rs` may call `app::commands::menu_command` for that, and nothing else in a layer calls the core.
2. **`src/main/platform/README.md`**:
   - The single-platform hook rule (prefix, one fallback written here) stays for hooks that code for every platform calls.
   - An interface that only one platform's code calls is gated once, at its `mod` and `pub use` in `platform/mod.rs`, with no fallbacks.
   - The same reworded rule as item 1, in this README's own words.
3. **`src/main/menus/README.md`**: `menus/` lists every menu on every platform with no `cfg`; `platform::context_menu` shows them.
4. **`src/renderer/README.md`**:
   - Read the platform only through `utils/platform.ts`.
   - Don't swallow a page call's rejection; log it.
   - Platform styles: a shared `<component>.css`, plus `<component>.mac.css` and `<component>.windows.css` for what differs. No platform overrides in the shared file (Stage 8).
5. **`.agent/plans/README.md`**: plans get a **Where it lands** section. Each new file, `State` field or call between layers names its part or layer, checked against `src/main/README.md`, and is re-checked when a decision changes. Add it to both examples.
6. **`.agent/workflow.md`**:
   - Under Iterative: when a round adds main-process files, `State` fields or calls between layers, review that part against the READMEs before committing, separate from approving the look.
   - In the verification ladder: code that compiles on one platform only needs `bun run check` on that platform. State that proof level.
7. **`.claude/skills/writing/SKILL.md`** (load the skill before editing it): Windows wording, such as Exit (Decision 4), Ctrl+ rather than ⌘, File Explorer, and Settings.
8. **`.agent/traps.md`**: on macOS, `bun run check` never compiles Windows-only code, and before Stage 1 it passed with warnings.
9. **`AGENTS.md`**: besides item 0, add at most one pointer to "Code for one platform". It stays short.
10. **Done.** Item 0 also gave reasons to the three README rules that lacked one (`db/`, `pages/`, `analytics/`). The core rule and call-direction line name "the main menu's popup in `menus/`" rather than `popup.rs`, which Stage 4 creates; Stage 4 may name the file once it exists.

### Stage 3: Context menus as a `platform/` interface

1. **The interface**, `platform/context_menu.rs`, platform-neutral with no `cfg` in it. Settle exact names while editing:
   - `MenuLook` (the system's or dark, as an off-the-record window's).
   - `show_context_menu(mt, owner: NativeView, point, items: &[MenuItem], keys: &[Shortcut], look, browser: Option<&Browser>, done: impl FnOnce(Option<String>))`. By the time `done` runs, a Chromium item has run, as Wren Runtime's own menus do.
   - `show_page_menu(mt, request, owner, items: Option<Vec<MenuItem>>, keys, look, done: impl FnOnce(String)) -> PopoverAnswer`:
     - `items` is Wren's list for the menu (`MenuItem::Page` items with Mini Wren among them), or `None` for Chromium's as Chromium built it.
     - On macOS, `None` answers `PopoverAnswer::Chromium`. On Windows, the engine draws Chromium's items either way.
   - `page_menu_changed(menu: ContextMenu)`.
2. **macOS**, `platform/macos/context_menu.rs`: today's `menus::show_context_menu` and `menus::show_page_menu` bodies (`create_context_menu`, `show`). It ignores `keys` and `look`, since Wren Runtime and AppKit handle them, and its `page_menu_changed` does nothing. Keep it free of AppKit so a Linux build could share it. Settle how (shared file or `#[path]`) only when Linux comes.
3. **Windows**, `platform/windows/context_menu/`:
   - `entries.rs` holds today's `app_entries`, `chromium_entries`, `chromium_entry`, `clean_separators`, `chromium_glyph` and `app_glyph`. For `MenuItem::Page` items it resolves each name against `menu.read()`.
   - `keys.rs` holds `format_windows_shortcut` and the lookup of `label_for`, from the `keys` passed in.
   - The cursor anchor for tabs and side panels.
   - The session remembers the `ContextMenu` it shows, so `page_menu_changed` can update or close it.
   - Behaviour change to confirm: a menu replaced by a new one now answers its page call with `None`, through `done(None)`. Today `dismiss_open` leaves it unanswered.
4. **`platform/mod.rs`**: gate the old Windows-only exports (`ContextMenuAnchor`, `ContextMenuEntry`, `windows_show_context_menu`…) away. They become private to `platform/windows/`. Drop every `allow(dead_code)`, fallback and `allow(unused_imports)` in `platform/context_menu.rs`.
5. **`menus/`**:
   - `menus/page.rs` builds the page menu's list once for both platforms, and shares the link rule (`LINK_OPEN_ITEMS`, enabled, anchor) with no copy.
   - `menus/mod.rs` and `menus/page.rs` lose `show_context_menu` and `show_page_menu`, and with them every `cfg_attr` and `#[cfg]`.
6. **Callers**:
   - The four `ipc/` callers (`menu.rs`, `items.rs`, `downloads.rs`, `site.rs`) find the owner view and look, read the shortcut list (`shortcuts::active(state)`, platform-neutral), and call `platform::show_context_menu`.
   - `app/callbacks.rs` finds the owner for a page menu (a tab's window, or a web view's: Settings, onboarding), calls `platform::show_page_menu` with the Mini Wren hand-off, and calls `platform::page_menu_changed` for `ChangeKind::ContextMenu`.
   - If finding the owner is more than a few lines, it becomes one shared function in `windows/`, to settle while editing.
7. **Delete** `ipc/context_menu/`, its re-exports, `OpenContextMenu`, `State::context_menu` and `shortcuts/labels.rs`.
8. **The new check**: add the IPC pairing rule to `check-boundaries.ts`. Every `src/main/ipc/<name>.rs`, apart from `mod`, `changes` and `told`, has `src/renderer/ipc/<kebab-name>.ts`.
9. **Docs**: fix the paths in `.agent/traps.md` (the `<wren-view>` cursor trap) and the comments in `app/callbacks.rs` and `app/mod.rs`. Update `platform/README.md`'s list if it names interfaces.
10. **Done, as built.** What differs from the steps above, settled while editing:
    - **`MenuStyle`** carries the look, the shortcut list (`shortcuts::active`) and an icon function, built by `menus::style(state, look)`. Each platform keeps its own style behind `MenuStyle::new`, as `KeyWatch` does: Windows keeps all of it, macOS nothing, since Wren Runtime draws keys and icons there and has no look option. That leaves no field unread on macOS, with no `allow`.
    - **Icons.** The engine's old `app_glyph` named `menus/` IDs, which `platform/` may not. Now `menus/mod.rs` maps an item's ID to a platform-neutral `platform::MenuIcon`, and the engine maps that to a Segoe glyph. Chromium's items and commands keep their glyph tables in the engine (`entries.rs`).
    - **Page menus** take the list function (`menus::page::page_menu`) instead of a list, so the Windows session lists again when Chromium changes the menu. `page_menu_changed(menu)` needs nothing else. On Windows the engine resolves each `MenuItem::Page` by name against Chromium's items, so both platforms now use the one Mini Wren rule.
    - **Owner and look** come from `windows/menus.rs` (`menu_look`, `page_menu_owner`), and the four `ipc/` callers share `ipc::show_menu`.
    - **Brought forward from Stage 4:** `menus/app_menu.rs` now lists Chromium's commands as `MenuItem::Chromium` with our labels, and the engine runs them on the window's Browser. Its `"chromium:"` ID table and `chromium_command` are gone, so the engine needed no stopgap for them. `ipc/menu.rs` still hands app items to `app::run_menu_command` until Stage 4.
    - **Behaviour change, as planned:** a menu replaced by another answers `done(None)`, so a page's call for it is answered with nothing chosen instead of left hanging. A page menu emptied by Chromium now closes with `done(None)` too.

### Stage 4: One main menu, shown two ways

The Windows popup behind the Wren Menu button is the main menu, shown as a popup instead of a menu bar. It lives with the tree it comes from, so the two can't drift, and `menus/` handles all of it.

1. **Split `menus/main_menu.rs` (729 lines) into `menus/main_menu/`**, as a pure move first, in its own commit:

   | File          | Holds                                                                                                                                                                                                                                                                      |
   | ------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
   | `mod.rs`      | What the folder holds and its files, the item IDs (`NEW_WINDOW`…), `main_menu()`'s tree, and setting it (`update_main_menu`, `update_front_menu`, the onboarding menu, the default browser and quit warning items): the menu bar where there is one, and the shortcut list |
   | `submenus.rs` | The tree's builders: `app_menu` (macOS's app menu, keeping Apple's name), `file_menu`, `edit_menu`, `view_menu`, `spaces_menu`, `history_menu`, `tab_menu`, `window_menu`, `help_menu`, `development_menu`                                                                 |
   | `front.rs`    | `Front` and what the window in front allows (`front_menu`, `allow`, `take_front_items`, `is_allowed`, `acts_on_front`, `allowed`, `space_item`)                                                                                                                            |
   | `popup.rs`    | The main menu as a popup, for a platform with no menu bar (step 2)                                                                                                                                                                                                         |

   `menus/mod.rs` keeps re-exporting what callers use today (`pub use main_menu::*` or a narrower list), so callers outside `menus/` don't change in this commit. Settle the exact split of `mod.rs` and `submenus.rs` while moving.

2. **`popup.rs`:**
   - `popup(state, browser)` takes `main_menu()`'s own tree and rearranges it for the popup: which menus become submenus, which fold into sections, and which items are left out (Hide Wren, the Window menu's system items). It adds what only the popup needs:
     - CHROMIUM items get `label: Some(..)` from one `ChromiumCommand` label table (Wren Runtime fills in labels only on macOS), and their enabled state from `Browser::is_chromium_command_enabled`.
     - APP items stay as they are.
     - The ROLE items it keeps become APP items with our IDs, so the engine never deals with system roles. Quit becomes `quit`, labelled "Exit" (Decision 4), run by `app/commands.rs` as today.
   - `show_popup(state, mt, window, point, browser)` shows it with `platform::show_context_menu` (Stage 3), passing the Browser so a Chromium item runs in the engine. It hands an APP choice to `app::commands::menu_command`, per the core rule from Stage 2.
   - **A drift test** walks `main_menu()` and `popup()`. It fails if an APP or CHROMIUM item of the main menu is in neither the popup nor a short written list of items left out on purpose, each with its reason. A new main-menu item then shows up in the popup or fails the test.

3. **`ipc/menu.rs`** shrinks to finding the window and Browser and calling `menus::main_menu::show_popup`. Rename the page call `menu.showAppMenu` to `menu.showMainMenu`, in `src/main/ipc/menu.rs` and `src/renderer/ipc/menu.ts` together, and in its caller (`WindowsCaptionBar`).
4. **Delete `menus/app_menu.rs`**, its hand-built tree, the `"chromium:<slug>"` table and `chromium_command`, along with their callers in `ipc/menu.rs` and the engine. Remove `app::run_menu_command`'s re-export in favour of the named call.
5. **Strings.** Move the Chromium labels the table still needs from `strings.menus.appMenu` to `strings.menus.chromium`, and remove the rest. `bun run check`'s unused-string check confirms none is left over. The button's label stays `strings.menus.app.menu` ("Wren Menu").
6. **The new check.** Add the `crate::app` rule to `check-boundaries.ts`: layers use only `State`, `strings`, `channel` and `main_thread`, and only `menus/main_menu/popup.rs` may call `app::commands::menu_command`, as the core rule says.
7. **Docs.** Update `menus/README.md` and `menus/mod.rs`'s file comment for the folder.
8. **Done, as built.**
   - `popup.rs` lays the popup out as written slots (`App(id)`, `Chromium(command)`, `Role(role, id, label)`, `Spaces`, `Submenu`) and fills each from `main_menu()`'s own tree, with its enabled state. A slot for an item the main menu lacks now, such as the development menu's in a release build, is left out.
   - Three tests: every APP and CHROMIUM item of a development build's main menu, Warn Before Quitting included, is placed or in `LEFT_OUT` with its reason (only Warn Before Quitting, macOS's alone); every slot names an item the main menu has; every command has a label and Quit reads Exit.
   - `app/commands` is `pub(crate) mod`, and the re-export `run_menu_command` is gone.
   - Strings: `menus.appMenu` became `menus.chromium` (Chromium's labels) and `menus.popup` (the popup's own submenus: Page, History and Data, Developer). `menus.app.exit` is new, and `menus.app.quit` ("Quit Wren") went, as nothing read it once the old popup was gone (the menu bar's Quit takes the system's label).
   - The check in `check-boundaries.ts` names `popup.rs` as the one caller of `app::commands::menu_command`, as `src/main/README.md` now does too.

### Stage 5: Platform and window cleanups

1. **The maximise watchers.** One helper in `ipc/window.rs`, used by both `handle_page_window` and `windows/open.rs`.
2. **The macOS placeholders.** Rename `is_maximized` and `watch_maximized` to `windows_*`, with the one fallback in `platform/window.rs`, as `set_windows_maximize_button` has, and drop the placeholders in `platform/macos/window/state.rs`. `request_close` stays: it is real on both platforms.
3. **`platform/windows/window/mod.rs`** (938 lines): move the Snap Layouts button code into the existing `caption.rs`, or split along whatever else it holds.
4. **The older `allow`s:**
   - `platform/updater.rs` (2), `paths.rs`, `keyboard.rs`, `property_list.rs`, `window.rs` (`WindowSize::FixedWidth`) and `platform/mod.rs` (2).
   - For each, decide whether it's a hook every platform's code calls (keep it, with its fallback) or an interface only one platform's code calls (gate it once, as Stage 2 says). Remove the `allow`.
   - Record which were which in this plan.
5. **The remaining `cfg`s inside function bodies:**
   - `pages/mod.rs` glass: becomes a `platform` constant.
   - `windows/open_urls.rs`: one test per platform.
   - `menus/download.rs`: an item-level `const` label, or a `platform` constant for the file manager's name.
6. **The new check**: add the rule against `#[cfg(...)]` on a block or statement inside a function body to `check-boundaries.ts`, outside `platform/macos/` and `platform/windows/`. Check first that it flags nothing else. Item-level `cfg`, `cfg_attr` and `cfg!()` stay allowed.
7. **`pending_menu_commands`** (Jump List commands held until startup finishes): this is startup, which is `app/`'s, so it stays. Fold the replay into one place in `app/mod.rs` and document the field. Change nothing else unless something turns up.

### Stage 6: `pins/mod.rs` into files by what they do

`pins/` is already a folder (`open.rs`, `settle.rs`, `tests.rs`). Split `mod.rs` (940 lines) along its actions, for example:

- `list.rs`: `to_list`, `split_in_list`, `split_pins`, `tab_pin_to_list`.
- `moving.rs`: `move_pin`, `move_by`, `goes_to_another_profile`, `come_here`.
- `closing.rs`: `close`, `close_then`, `close_where`, `let_go`, `delete`, `remove`.
- `mod.rs` keeps the rest and lists the files.

Callers keep calling `pins::action(...)`, through re-exports. Pure moves, verified by `bun run test:cargo` and `bun run test:drags`. Ask before running `test:drags`: it builds and runs `Wren.app` behind your windows, once for this stage.

### Stage 6b: One shape for `platform/`

Approved after Stage 6. Today `platform/` answers "this platform lacks it" three ways (a fallback in the interface, a gated export, a stand-in in the platform's folder); names change across the boundary (`set_windows_maximize_button` calls `set_maximize_button`); the prefix moves (`macos_open_full_disk_access`, `set_macos_buttons`); and wrappers and facts are shaped differently. One rule replaces the two hook rules:

1. **Every item in `platform/` exists on every platform, under one name, and each platform's folder implements it.** An interface file (`platform/<x>.rs`) holds the documented item and a one-line call into `current::<x>::<same name>`, with no `#[cfg]`; only `platform/mod.rs` picks the platform's folder.
2. **"Not here" is the platform's own answer:** None, `Unsupported` or nothing, in its own folder, as the interface's doc says. A stand-in for a feature the platform lacks yet is listed in `WINDOWS_CHECKLIST.md`; a type only one platform builds yet carries `#[cfg_attr(target_os = "…", expect(dead_code, reason = "…"))]`, the one `cfg_attr` an interface file may have.
3. **No platform `#[cfg]` outside `platform/`,** but the crate's entry points (`main.rs`, `lib.rs`). A `cfg!()` choosing between values that both compile everywhere may stay where it is (`shortcuts::Platform::CURRENT`, `pages/`' glass, `import/source.rs`).
4. **Names:** by what it does; one platform's alone takes its prefix first (`windows_show_system_menu`, `macos_set_buttons`), identical in every folder. A type wraps its platform's type of the same name. A platform fact sits in the file it is about.

Steps:

1. Rewrite `platform/README.md`'s rules and `src/main/README.md`'s "Code for one platform" to the rule above.
2. `window.rs`: every method passes through under its own name; macOS's and Windows' folders implement each, prefix first. `WindowSize::FixedWidth` folds into `Resizable { size, min, fixed_width }`, which both platforms honour (Windows' handling comes back from before `0c1491b6`), and the Settings window's size becomes `platform::SETTINGS_WINDOW_SIZE`.
3. `system.rs`, `installed_apps.rs`, `paths.rs`, `property_list.rs`: no gates or fallbacks; Windows implements each (`home_dir` for real).
4. The Safari importer compiles everywhere (it is listed only where `com.apple.Safari` is installed).
5. `secrets`: the platforms' `Key` becomes `BrowserKey`. Facts move to their files (`QUITS_WITH_LAST_WINDOW`, `HAS_NATIVE_WINDOW_BUTTONS` to `window.rs`; `SHOW_IN_FILE_MANAGER` to `files.rs`; `HAS_QUIT_WARNING`, `HAS_MAIN_MENU` to `system.rs`).
6. Windows' stand-ins (apps, secrets, shortcut, files, installed apps, key watch, updater) say "none here" in their docs and in `WINDOWS_CHECKLIST.md`; the three `allow`s become `expect`s.
7. `windows/open_urls.rs`' platform tests move to each platform's `apps.rs`.
8. The check replaces Stage 5's: no platform `#[cfg]` outside `platform/` but the entry points, and none in an interface file but rule 2's `expect`.

### Stage 7: Renderer cleanups

1. **One platform helper** in `utils/platform.ts`, taking an optional platform for tests as `hasNativeWindowButtons` does. Use it in `state/window.ts`, `omnibox/field.ts`, `theme-picker.tsx`, `answer-keys.ts` and `steps/default-browser.tsx`. Move `hasNativeWindowButtons`' test with it.
2. **Replace the eight `.catch(() => {})`** with one shared handler that logs.
3. **Move `WindowsCaptionBar`** to `components/window-caption.tsx`.
4. Proof: `bun run check`, `bun run test:ts`.

### Stage 8: The CSS split

For `settings.css`, `menu.css` and `switch.css`, `fluent.css` stays as the Windows palette:

1. Read each rule, and sort its declarations into shared, macOS-only and Windows-only.
2. Write `<component>.css` with only what both platforms share, and `<component>.mac.css` and `<component>.windows.css` with what differs. Each platform file scopes its rules by `:root[data-platform="…"]` once. Rules that today are a macOS base plus a Windows override become one rule in each platform file, so nothing out-specifies another platform's rule.
3. Fix the trap's root cause along the way: classes reused across components, such as `settings-group` for More Settings' capsule, get their own class.
4. Remove the trap from `.agent/traps.md` if the split makes it impossible, or reword it.
5. **Proof that nothing changed on screen:**
   - First check whether Settings, a menu and a switch render outside the app (Vite alone, `hasApp` false). If they do, take headless-Chrome screenshots of each with `data-platform` set to `mac` and to `windows`, in light and dark, before and after, and compare them pixel by pixel. This doesn't launch `Wren.app`.
   - If they don't render, the user checks both platforms instead.
   - Per the workflow, keep this stage uncommitted until the user has looked.

### Stage 9: Close-out

1. Re-read this plan end to end, confirm every item is done or deliberately deferred (with the reason), and record each stage's proof level.
2. Read the full diff of the plan's commits as a reviewer, against every README touched.
3. Move this plan to `.agent/plans/completed/`.

## Verification

- **Every commit**: `bun run check` (warnings now fail), `bun run test:cargo`, `bun run format`. Add `bun run test:ts` for renderer stages.
- **Windows**: stages 1, 3, 4 and 5 touch code only Windows compiles. Check them on Windows per Decision 1. Until then a stage's proof level is "checked on macOS only".
- **Live tests** (ask first, as they build and run `Wren.app` behind your windows):
  - `bun run test:e2e --scenario downloads` after Stage 3, since the download menu moves.
  - `bun run test:drags` once after Stage 6.
- **User checks in `Wren.app` (macOS)**, after Stage 3:
  1. Right-click a link: Open Link in Mini Wren is where it was, and opens a Mini Wren.
  2. Right-click a sidebar item and a download, and open page info's permission and More menus: each shows and does what it did.
  3. Right-click a text field in Settings: Chromium's menu, as before.
- **User checks in `Wren.exe` (Windows)**, after Stages 3–5:
  1. The same menus, plus Chromium's text field menu.
  2. Open a menu while another is open: the first closes and the second works.
  3. A page menu that updates while open (spelling suggestions) updates.
  4. The Wren Menu button's popup has every item it had, with the same enabled state, and Exit or Quit works.
  5. Snap Layouts, maximise and restore, and the system menu still work.
- **Stage 8**: pixel comparison, or user checks of Settings, menus and switches in both apps, light and dark.
- **Close-out (Stage 9).** Every stage is done; none deferred. A sweep found no stale names or paths left from the old designs, and every source file is under 1,000 lines (the largest 860). An independent review of the whole diff against the READMEs found no defects. At the final commit, `bun run check`, `bun run test:cargo` (214) and `bun run test:ts` (97) exit 0 on Windows, as `check`, `test:cargo` and `test:ts` do on macOS.
- **Left to the user, at close-out.** Every stage is checked and unit-tested on both platforms (renderer stages on macOS, as their code is the same on both). `test:e2e --scenario downloads` and `test:drags` passed. The user approved Stage 8 after looking. Not reported as seen running: the user checks above for Stages 3 to 5 (the context menus and the Wren Menu popup in both apps, and Windows' window behaviour), and the Settings window's fixed width on macOS and free resizing on Windows after Stage 6b.
