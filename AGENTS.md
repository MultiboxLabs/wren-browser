# Working on Wren Browser

Wren Browser is an open-source macOS browser built on Wren Runtime. Read this file before your first edit.

Trust the code over any document. If a document disagrees with the code, fix the document in the same commit.

## How Wren is built

Agents often assume Wren is Electron, or that it uses Chrome's own toolbar, tab strip and omnibox. It does neither.

- **Rust main process.** `src/main/` owns windows, spaces, pins, profiles, settings, storage and platform glue. It calls Wren Runtime, a closed-source library wrapping a prebuilt Chromium. Wren Runtime's source isn't in this repository. Look up its `AGENTS.md`, guides and C headers under `.wren/runtime/` instead of guessing.
- **React interface at `wren://`.** `src/renderer/` draws the sidebar, omnibox, find bar, dialogs, menus and popovers in Wren Runtime's web views. Chromium's own UI shows only where Wren lets it, such as bubbles anchored to Wren's pages and `chrome://` pages restyled from `extensions/wren-components/chrome-pages/`.

| Path              | Contents                                                                                                                                 |
| ----------------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| `src/main/`       | Rust main process: core (`app/`), user-facing parts and five outer layers ([src/main/README.md](src/main/README.md))                     |
| `src/renderer/`   | React interface: `pages/`, `components/`, `state/`, `ipc/`, `perf/`, `e2e/`, `utils/` ([src/renderer/README.md](src/renderer/README.md)) |
| `src/strings/en/` | Source catalog for every string people see or hear                                                                                       |
| `extensions/`     | Bundled `uBlock0.crx` and `wren-components` (`chrome://` restyles and page bridge)                                                       |
| `scripts/`        | Build, dev, check, test, notice and publish scripts run with Bun                                                                         |
| `.wren/runtime/`  | Installed Wren Runtime release: C headers, Rust crate, `wren.d.ts` and guides (gitignored)                                               |
| `docs/`           | Maintainer reference for building, channels, checks and publishing                                                                       |
| `.agent/`         | Agent workflow, verified traps, living plans and gitignored `local/notes.md`                                                             |

## Hard rules

These do not bend.

- **Keep platform code in `src/main/platform/`.** Never use `objc2` or AppKit outside `src/main/platform/macos/`, or the `windows` / `windows_sys` crates outside `src/main/platform/windows/`. The rest of the app calls only what `platform/` exports ([src/main/platform/README.md](src/main/platform/README.md)).
- **Keep Radix UI in `src/renderer/components/ui/`.** Never import `radix-ui` from anywhere else. Use or add a wrapper there.
- **Never name a browser Wren takes its design from,** in code, comments, commits, plans or the UI. Describe the behaviour instead. Naming a browser Wren imports from, as `src/main/import/` does, is fine.
- **User-only actions.** Never run `bun run publish` without `--dry-run`, and run `--dry-run` only when the user asks. Never push unless the user asks. Never launch `Wren.app` or `Wren\Wren.exe` on screen (`bun run dev`, `bun run start`, `bun run test:perf`) without asking first, as the user tests UI changes themselves.
- **Public OSS git hygiene.** Check `git branch --show-current` and `git diff --stat` before committing, and commit only your own files. Never add a `Co-Authored-By` trailer. Never commit secrets, personal paths, signing identities, machine details (hostnames, IPs, usernames, hardware) or closed-source Wren Runtime internals, in code, docs, plans or commit messages. Refer to machines generically, as "this Mac" or "the Windows laptop".
- **Honest proof.** Judge every command by its exit code. Keep proof levels distinct: written, checked (`bun run check`), unit-tested (`bun run test:ts`, `bun run test:cargo`), live-tested (`test:e2e`, `test:drags` or `test:perf`) or checked by the user in a window, on each platform the code compiles for. Never claim a change was seen running if it wasn't.

## How rules change

The hard rules above never bend. The structure rules in the folders' `README.md`s (layers, call direction, layout, renderer conventions) can change, and each says why it exists.

- **Reword a rule rather than work around it.** When a structure rule blocks a design that serves its reason better, propose new wording to the user. Once they approve, change the `README.md`, and the rule's check in `scripts/check-boundaries.ts` if it has one, in the same commit as the code.
- **No exceptions in code.** No allowlists in the checks and no "allowed here because" comments. A case that needs one rewords the rule to cover it.
- **Never break a rule silently.** A plan names each rule its design changes, as a decision.

## Engineering mindset

- **Push back.** If a request has flaws, hidden costs or a simpler design, say so before writing code and suggest alternatives. Never quietly add conditions or narrowings the user didn't ask for.
- **Fix it where the information is.** When the app has to guess something Wren Runtime could tell it, propose the Wren Runtime API change instead of stacking guards here.
- **Refactor before stacking.** Prefer a small cleanup over a local workaround. Keep files under 1,000 lines by splitting along what their parts do before they pass that mark. Read the whole diff as a reviewer before calling work done.
- **Look like the platform, in the renderer.** Match macOS's look and behaviour in React rather than native integration, because Windows and Linux are planned.
- **Don't walk past bugs.** Fix a trivial, clearly safe bug you spot in passing, or tell the user clearly so it isn't lost.
- **Keep repository docs sharp, never private agent memory.** When real work turns up a non-obvious trap, a stale fact or a better rule, update `.agent/traps.md`, `.agent/workflow.md`, `docs/` or the folder's `README.md` directly. Keep `AGENTS.md` short, and never stash project knowledge in provider-specific memory folders. Put machine-local facts (other machines and how to reach them, Rex or SSH details, local quirks) in `.agent/local/notes.md`, which is gitignored, so every agent on this machine shares them. Create it if missing, and keep it a short, current reference.

## Conventions

- **Main process layout.** Follow [src/main/README.md](src/main/README.md) and each folder's `README.md`. Handlers translate, actions are `part::action(state, …)` and count once, and `src/main/tabs/roles.rs` is the sole table of what each tab is. Code for one platform lives only in `src/main/platform/`'s folders ([Code for one platform](src/main/README.md#code-for-one-platform)).
- **Change both sides of IPC together.** Pair every change in `src/main/ipc/<name>.rs` with `src/renderer/ipc/<name>.ts` in the same commit.
- **UI text lives in `src/strings/en/`.** Read every string by its whole path (`strings.file.group.key` or `strings::file::group::KEY`) so `bun run check` sees it ([docs/development.md](docs/development.md#the-uis-text)).
- **Import by `@/` across renderer folders.** Use `@/` for anything outside the file's own folder and `./` within it, never `../`.
- **Follow the `writing` skill for user-facing text.** Load [.claude/skills/writing/SKILL.md](.claude/skills/writing/SKILL.md) before writing UI strings (`src/strings/en/`), public docs (`README.md`, `docs/`) or release notes.

## How we work

Pick the mode that fits the task's risk and uncertainty, state it up front, and let the user override it. For `Plan` and `Iterative`, read [.agent/workflow.md](.agent/workflow.md) first.

| Mode      | When to use                                                                    | Process                                                                                                                                  |
| --------- | ------------------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------------------------------------------------- |
| Quick     | Small, clear fix or cleanup                                                    | No plan file. Inspect, fix, run targeted checks, commit. Ask only if a real trade-off or larger scope appears.                           |
| Plan      | Medium or large change whose scope can be settled up front                     | Write a short living plan in `.agent/plans/<name>.md`, get one approval, then carry it out end to end while updating the plan as you go. |
| Iterative | Visual styling, motion, perf or Chromium probes where step 2 depends on step 1 | Keep a lightweight living plan in `.agent/plans/<name>.md`. Loop slice by slice with the user, updating findings each round.             |

Commit directly to `main` unless the user asks for a branch. Run `bun run check` and `bun run format` before every commit. Use `feat:`, `fix:` or `chore:` with a lowercase summary of what changed and why.

## Commands

```sh
bun run check      # strings, cn tables, chrome-pages, React Compiler, boundaries, clippy (warnings fail), tsc
bun run format     # Prettier and rustfmt
bun run test:ts    # TypeScript unit tests (Bun, needs no Wren Runtime)
bun run test:cargo # Rust unit tests (.cargo/config.toml on macOS, scripts/test-cargo.ts on Windows)
bun run test:e2e   # scenario-based E2E suite behind your windows (--scenario, --list, --no-build, --quick)
bun run test:drags # alias for `bun run test:e2e --scenario sidebar-drags`
bun run test:perf  # sidebar performance budget against 200 tabs (needs window in front)
bun run build      # builds Wren.app (macOS) or Wren\Wren.exe (Windows) (--channel stable|beta|dev, --debug, --quick)
bun run dev        # Vite dev server + Wren (ask before launching; restart after Rust changes)
bun run start      # builds and opens Wren (ask before launching)
```

## Where to read next

Read only the file for what you are touching.

| Need                                                                                                    | File                                                               |
| ------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------ |
| Planning, iterative rounds, verification ladder, UI checks, commits, close-out                          | [.agent/workflow.md](.agent/workflow.md)                           |
| Non-obvious renderer, main-process and build traps with their symptoms                                  | [.agent/traps.md](.agent/traps.md)                                 |
| Living plan format and archiving plans                                                                  | [.agent/plans/README.md](.agent/plans/README.md)                   |
| Main process architecture, parts, layers and call direction                                             | [src/main/README.md](src/main/README.md)                           |
| Renderer layout, `TabsStore`, React Compiler and UI rules                                               | [src/renderer/README.md](src/renderer/README.md)                   |
| Channels, `wren://` pages, UI strings, bundled data, perf and E2E runs                                  | [docs/development.md](docs/development.md)                         |
| Signing, notarising, DMG, deltas and releasing                                                          | [docs/publishing.md](docs/publishing.md)                           |
| Machine-local setup (gitignored: other machines, Rex, local quirks; read if present, create if missing) | `.agent/local/notes.md`                                            |
| Wren Runtime C API, Rust SDK, `wren.d.ts` and runtime rules                                             | `.wren/runtime/AGENTS.md`                                          |
| Naming, British spelling and macOS phrasing for UI strings, public docs and release notes               | [.claude/skills/writing/SKILL.md](.claude/skills/writing/SKILL.md) |
