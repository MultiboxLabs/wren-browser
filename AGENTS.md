# Working on Wren Browser

Wren Browser is an open-source browser built on Wren Runtime. It runs on macOS, its Windows port is under way, and Linux is planned. This file stays near 1,250 words: a new line displaces an old one.

## How Wren is built

Wren is not Electron, and it uses none of Chrome's own toolbar, tab strip or omnibox.

- **A Rust main process, `src/main/`,** owns windows, spaces, pins, profiles, settings and storage. It calls Wren Runtime, a closed-source library that wraps a prebuilt Chromium. Look up its `AGENTS.md`, guides and C headers in `.wren/runtime/` instead of guessing.
- **A React interface at `wren://`, `src/renderer/`,** draws the sidebar, omnibox, find bar, dialogs and menus in Wren Runtime's web views.

## Good work

Write code as the engineer who will maintain it for years. Clean, well-placed code matters more than finishing quickly, and a change that passes `bun run check` can still be wrong. Lazy work looks like this: a feature in the nearest file instead of its owner's, a second hand-kept copy of a menu, a table or a rule, a helper copied inline, a stub that answers something false, a path left behind after the design changed, a warning silenced instead of fixed, a name or comment the change made wrong.

- **Push back.** If a request has a flaw, a hidden cost or a simpler design, say so before writing code. Never narrow what was asked with a condition of your own.
- **Mend what you build on.** If the code under your change is tangled, misplaced or stale, put it right first instead of adding one more special case to it. Ask before a refactor that reaches a feature the task doesn't name. When only Wren Runtime knows the answer, propose the API change.
- **Keep it small.** Split a file before it passes 1,000 lines. A new crate is the user's decision.
- **Don't walk past a bug.** Fix it if that is trivial and safe, or tell the user.

**Done is three things, reported apart** for each platform the code compiles for. The checks and their exit codes. That you read the whole change against the READMEs it touches, new and untracked files included (`git status -uall`). What was seen working, and whether a unit test, a live test or the user saw it. Say what is unverified. Green checks prove hygiene, not structure.

## Where code goes

Before you add, move or delete a file, a `State` field or a call between folders in `src/main/`, or change what a function there decides, read [src/main/README.md](src/main/README.md) and the README of each folder you touch. Before renderer work, read [src/renderer/README.md](src/renderer/README.md).

Find the code that owns the decision today, and ask whether a menu, a key, Chromium or startup would need the same step. If so, it belongs to a feature in `src/main/features/`, and pages and menus only call it. Say where each new piece lands and which README line puts it there. When the caller, the transport or the platform changes, ask again, and delete the path the new design replaced.

Stop and ask when no README gives a piece a home, when a rule would have to change, when an approved decision would be reversed, or when you would write a second copy of something.

- **A handler translates.** One in `src/main/ipc/` reads the call, calls one feature action and answers. A file in `src/main/menus/` lists a menu and hands back the choice. Code that does more is out of a menu's or key's reach.
- **An action is `feature::action(state, …)`** and counts what a person asked for, once. Only `src/main/app/mod.rs` defines methods on `State`, so misplaced methods cannot hide.
- **One funnel per stateful write.** When a Chromium or DB call needs pre-work (placeholders, peeks, broadcasts, analytics) or cleanup, wrap it in one function taking options and forbid calling the raw primitive elsewhere. Keep requesting a change separate from reacting once Chromium confirms it.
- **`src/main/features/tabs/roles.rs` alone says what a tab is.** A tab two places describe differently stays open with no row in the sidebar.
- **A call is declared once,** in the `contract!` of `src/main/ipc/<name>.rs`. `bun run codegen:ipc` writes `client.ts` and `relay.ts` in `src/renderer/ipc/`. Commit them with it, and never edit either.
- **Platform code lives in `src/main/platform/`** behind a cross-platform interface. `objc2`/AppKit stay in `platform/macos/`, `windows`/`windows_sys` in `platform/windows/`, as neither machine compiles the other's code.
- **UI text lives in `src/strings/en/`,** read by its whole path (`strings.file.group.key`, `strings::file::group::KEY`), so `bun run check` finds unread keys.

## Limits

- **User-only actions.** Never push, publish, sign or notarise unasked. `bun run publish` runs only with `--dry-run`, when asked. Ask before anything that opens Wren: `bun run dev`, `bun run start`, `bun run test:e2e` and `bun run test:perf`. The user tests the UI themselves, and a test run takes minutes and can come to the front of their screen.
- **A shared checkout of a public repository.** Others edit it while you do. Before committing, read `git branch --show-current`, `git status` and `git diff --cached`. Commit only your own changes, staged by path, and leave everyone else's as they are, staged or not. Check a commit is not on `origin` before amending it. Never commit secrets, personal paths, signing identities, machine details or Wren Runtime internals. Say "this Mac" and "the Windows laptop".
- **Never name a browser Wren takes its design from,** anywhere. Describe the behaviour. One Wren imports from may be named.
- **What you learn goes in the repository,** never in a provider's private memory, which other agents can't read. Machine-local facts go in the gitignored `.agent/local/notes.md`.
- **Rules change in their own commit,** never mid-task or on a one-word reply ([.agent/workflow.md](.agent/workflow.md) says how). Code says what happens today and a rule says what must stay true: fix a stale fact where you find it, and never reword a rule to excuse code that breaks it.

## How to work

- **Small and clear: do it.** A medium or large change gets a short plan in `.agent/plans/` and one approval first. Work on a look needs no plan file.
- **A hand-off names its reading.** A prompt for another agent lists the README of every folder in scope, the decisions settled and what is unverified.
- **Offer a second reader** before committing a change that adds a main-process file, a `State` field or a call between folders, or that follows a change of design. Another model then reviews its structure ([.agents/skills/structure-review/SKILL.md](.agents/skills/structure-review/SKILL.md)). It costs a spawn, so ask.
- **Commits** go on `main` unless a branch is asked for, one coherent change each, after `bun run format` and the checks its kind of change needs. The subject is short, as a person would write it: `fix: keep peek edges in sync`. `feat:`, `fix:` or `chore:`, lowercase. When the reason isn't plain from it, add a description of a sentence or two. Never a list of files, and no `Co-Authored-By`.

## Commands

```sh
bun run check      # every static check; warnings fail
bun run format     # Prettier and rustfmt
bun run codegen    # the generated modules; codegen:<name> for one
bun run test:ts    # TypeScript unit tests
bun run test:cargo # Rust unit tests
bun run test:e2e   # scenarios in a real app; ask first (--scenario, --list)
bun run build      # Wren.app or Wren\Wren.exe (--channel stable|beta|dev, --debug, --quick)
```

## Read before you act

- [.agent/workflow.md](.agent/workflow.md) before you plan, hand off, pick checks, close out or change a rule.
- [.agents/skills/writing/SKILL.md](.agents/skills/writing/SKILL.md) before you write UI text, public docs, release notes, a rule, a README or a comment.
- [.agent/traps.md](.agent/traps.md) when something fails in a way that makes no sense.
- [docs/development.md](docs/development.md) and [docs/publishing.md](docs/publishing.md) to build, test or publish beyond the commands above.
