# Agent workflow

How to plan, carry out, verify and close out work in Wren Browser. Keep process proportional to risk.

## Choosing a mode

State which mode you are taking before starting, and let the user override it at any time.

### Quick

Use for small, clear fixes, doc edits or focused cleanups where the cause and fix are plain.

- Skip writing a plan file.
- Inspect the code, make the change, run the checks that cover what you touched, and commit.
- Stop and ask only if you hit a real design trade-off, larger scope than expected or a user-only action.

### Plan

Use for medium or large work whose scope can be surveyed once up front, such as a new feature, a cross-cutting refactor or a runtime upgrade.

1. **Investigate first.** Read the relevant Rust, React and `.wren/runtime/` files directly. If a task describes a bug or missing Wren Runtime capability, check the code and `.wren/runtime/include/` before assuming a workaround is needed.
2. **Write one short living plan** in `.agent/plans/<name>.md` (see [plans/README.md](plans/README.md)). Cover the goal, non-goals, key files, where each new piece lands, only the decisions that actually need user input (each with a recommendation), natural stages and how you will verify it. Settle anything cheap to confirm by reading the code, and leave minor implementation details open until you are editing.
3. **Get one approval.** Present the plan and its decisions, and wait for the user to approve before starting.
4. **Carry it out end to end.** Once approved, work straight through the stages without pausing after each one, updating the plan on disk as reality settles open details. Interrupt the user only for a new design decision, an unrelated subsystem refactor, a real blocker or a visual check in `Wren.app`.

### Iterative

Use when step 2 depends on seeing step 1, such as visual styling, sidebar motion, performance tuning or probing Chromium behaviour.

1. Start a short living plan in `.agent/plans/<name>.md` with the goal, open questions and the first concrete slice.
2. Carry out the slice, collect real evidence, and update the plan with what you learned and what comes next.
3. Review findings with the user and repeat until the behaviour or look settles. Once it settles, do a cleanup pass to remove leftover experiments before the final commit.
4. When a round adds main-process files, `State` fields or calls between parts or layers, review where they sit against the `README.md`s before committing, apart from the look. A look the user approves says nothing about where its code belongs.

### Compaction-safe living plans

Chat context can compact at any point. Treat the active file in `.agent/plans/<name>.md` as the single place a fresh session can resume from with no chat history.

- Keep a `## Progress and current state` section near the top of the plan.
- Update the file on disk after every stage, commit, decision change or non-obvious finding.
- Keep it self-contained: settled decisions, completed commits, measurements, key findings and the exact next step.
- After any compaction, re-read the active plan in full before editing code.
- Plans in `.agent/plans/` are tracked in git (only legacy plans in `.agent/plans/old/` are gitignored). Fold routine plan updates into real commits, and keep secrets, personal paths, machine details and closed-source Wren Runtime internals out of them.

## Refactoring and spotted issues

- **Refactor before stacking.** If the area you are changing is tangled or holds duplicated logic, clean it up first, ideally in its own commit before the feature commit.
- **Ask before cross-cutting refactors.** If a clean fix wants to reshape an unrelated part of the app, explain what you found and ask whether to do it now or leave it for later.
- **Review the whole diff.** Before handing off or committing a complex change, read the full `git diff` critically for broken invariants, stale comments, missed IPC pairs or regressions on nearby paths.
- **Change rules by approval, never by exception.** When a design needs a structure rule in a `README.md` changed, make the new wording a decision in the plan. Once approved, change the rule, and its check if it has one, in the same commit as the code. Never add an allowlist or an "allowed here" comment ([AGENTS.md](../AGENTS.md#how-rules-change)).
- **Never walk past a real bug.** Fix it immediately if trivial and clearly safe. Otherwise tell the user what you spotted so it isn't lost.

## Verification ladder

Run the narrowest checks that actually verify what you changed while iterating, and run the full check before committing. Judge every command by its exit code.

| What changed                                       | Before committing                                                                                                                     | Extra checks when relevant                                                                                                                                                         |
| -------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Docs or comments only                              | `bun run format`                                                                                                                      | Check every named path and command against the tree                                                                                                                                |
| Renderer UI, styles or `src/strings/`              | `bun run check && bun run test:ts && bun run format`                                                                                  | `bun run test:e2e` (or `--scenario <name>`) if sidebar, drags, peeks, spaces, omnibox, find or downloads UI changed. Ask before `bun run test:perf` if sidebar render cost changed |
| Main process (`src/main/`)                         | `bun run check && bun run test:cargo && bun run format`                                                                               | `bun run test:e2e` if tabs, pins, peeks, spaces, omnibox, find, downloads or sidebar drops changed                                                                                 |
| IPC pair (`src/main/ipc/` and `src/renderer/ipc/`) | Read both sides to confirm matching names and shapes, then `bun run check && bun run test:ts && bun run test:cargo && bun run format` | `bun run test:e2e` if covered browser messages changed                                                                                                                             |
| Code only one platform compiles                    | The main process row on this machine, then `bun run check && bun run test:cargo` on that platform                                     | Record the proof level per platform. For Windows from this Mac, `.agent/local/notes.md` says how to reach a Windows machine, if there is one                                       |
| `extensions/wren-components/chrome-pages/`         | `bun run check && bun run format`                                                                                                     | `bun run check` runs `scripts/check-chrome-pages.ts` against `.wren/runtime/`                                                                                                      |

- `bun run test:e2e` builds Dev `Wren.app` and runs scenario checks (`sidebar-drags`, `peeks`, `spaces`, `omnibox-find`, `downloads`) behind your windows, confirming every open tab has a row (`bun run test:drags` runs `sidebar-drags` alone; pass `--quick` for faster local rebuilds).
- `bun run test:perf` needs the window in front on a quiet Mac for numbers you can trust. Ask before running it.

## UI, styling and window checks

- **Don't launch `Wren.app` without asking.** The user tests visual and interactive changes themselves. Give a short numbered checklist of what to try and what should happen, and say plainly what wasn't seen running. Flag any guessed value or cause as a guess.
- **Keep visual and styling work uncommitted while iterating.** The user often reviews several rounds before approving a look. Wait until they say it's right, do a cleanup pass, then commit cleanly.
- **Match a given reference first.** When the user points at a reference implementation or design, follow its technique and numbers in fresh code of our own rather than substituting a cheaper shortcut. Deviate only where they ask or where it cannot work here, and say why.
- **Inspect recordings frame by frame.** When the user shares a screen recording of a motion or layout bug, extract contact sheets with `ffmpeg -i <file> -vf "fps=30,scale=420:-1,tile=6x6" sheet%d.png` and read them instead of guessing.
- **Never add unrequested conditions.** If you think a behaviour should be narrowed, make it a decision for the user instead of baking it in quietly.

## Commits

- Commit directly to `main` unless the user asks for a branch.
- Check `git branch --show-current` and `git diff --stat` before committing. Commit only your own files.
- Use one commit per coherent change. Prefix with `feat:`, `fix:` or `chore:` and a lowercase summary explaining what changed and why. Never add a `Co-Authored-By` trailer.
- Push only when the user asks.

## Closing out an item

1. Re-read the active plan end to end and confirm every planned piece and check is done, calling out anything deliberately deferred.
2. Update the plan's `Progress and current state` to its final state and move the file into `.agent/plans/completed/`.
3. If the work turned up a non-obvious trap, a stale doc or a better rule, update [.agent/traps.md](traps.md), this file, `docs/` or the relevant folder's `README.md` before finishing.
