# Agent workflow

How to plan, check, hand off and close out work on Wren Browser, and how its rules change. [AGENTS.md](../AGENTS.md) says when to read this.

## Plans

A medium or large change gets a plan before any code: `.agent/plans/<name>.md`, 150 lines at most, written for an agent that has only the plan and the code. Read the code and `.wren/runtime/` first instead of assuming. The user approves it once. Plans are public, so `AGENTS.md`'s limits apply to them.

| Section                    | What it holds                                                                                                                                 |
| -------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| Progress and current state | Status (`proposed`, `approved`, `in progress`, `completed`, `rejected`), commits so far, the exact next step. No history                      |
| Goal and non-goals         | What happens today, what changes, what stays out                                                                                              |
| Read first                 | The README of every folder in scope, and the files that matter                                                                                |
| Decisions                  | Only what the user must choose, numbered, each with a recommendation and its reason. A rule that would have to change is one                  |
| Where it lands             | Each new file, `State` field and call between folders, the README line that gives it a home, and the one source any list or copy derives from |
| Stages                     | Each ends in a working app and one commit                                                                                                     |
| Verification               | The checks on each platform the code compiles for, and what the user should try in the app                                                    |

Once approved, work through the stages without waiting between them. Stop for what `AGENTS.md` says to stop for, for a refactor that reaches into a part the plan doesn't name, and for anything only the user can do. When the design changes along the way, go back to "Where it lands" before writing more. Keep the plan current as you go: record a decision, a finding or a measurement when it changes, and commit the update with the work. A fresh session resumes from the plan alone, so after compaction read it in full before editing.

## Work on a look

Styling, motion and layout settle by being seen, so they need no plan file. Say what you will try in a line or two, then build it.

- **The user checks the UI.** List what to try and what should happen, say what was not seen running, and mark a guess as a guess.
- **Keep it uncommitted until the user says it's right,** then tidy it and commit it as one.
- **Match a reference first.** Follow its technique and numbers in code of our own. Depart only where the user asks or where it cannot work here, and say which.
- **Read a recording frame by frame.** `ffmpeg -i <file> -vf "fps=30,scale=420:-1,tile=6x6" sheet%d.png` makes contact sheets.
- **A look the user approves says nothing about where its code belongs.** When a round needs a new main-process file, a `State` field or a call between folders, read the READMEs and say where it lands before you write it, as `AGENTS.md` asks of any change.

## Checks

Run the narrowest check that covers the change while working, and these before a commit. Judge each by its exit code.

| What changed                               | Before committing                                                              |
| ------------------------------------------ | ------------------------------------------------------------------------------ |
| Documents or comments only                 | `bun run format`, and every path and command they name exists                  |
| Renderer, styles or `src/strings/`         | `bun run check && bun run test:ts && bun run format`                           |
| Main process                               | `bun run check && bun run test:cargo && bun run format`                        |
| An IPC pair                                | Both rows above, after reading both sides for matching names and shapes        |
| Code one platform alone compiles           | The same checks on that platform. `.agent/local/notes.md` says how to reach it |
| `extensions/wren-components/chrome-pages/` | `bun run check && bun run format`                                              |

`bun run test:e2e` (or `--scenario <name>`) drives tabs, pins, peeks, spaces, the omnibox, find, downloads, sidebar drops and maximising the window in a real app. Ask before running it or `bun run test:perf`, and run each at most once per change: it builds the app, takes minutes, and can bring its window to the front of the user's screen. For performance work, measure before and after, so a gain is a number.

## Handing off

A prompt for another agent or thread carries five things: the commit it starts from, the README of every folder in scope by path, the decisions already settled, when to stop and ask, and what has been proved so far on which platform. A list of process documents is not a hand-off.

## A second reader

Before committing a change that adds a main-process file, a `State` field or a call between folders, or that follows a change of design, offer the user a structure review by a different model (`.agents/skills/structure-review/SKILL.md`). It costs a spawn, so ask first.

## Closing out

1. Re-read the plan and confirm every piece and check is done. Name what was deferred.
2. Replace the plan with a record of about ten lines in `.agent/plans/completed/`: the commits, the settled decisions and what was deferred. Git keeps the rest.
3. After a large item, run the session review (`.agents/skills/session-review/SKILL.md`). It is how a trap, a stale fact or a better rule reaches these documents.

## How rules change

- **In their own commit,** never in the middle of a task or on a one-word reply. Propose the exact wording, the commit or session that showed the need, and what the change removes.
- **A rule states its reason,** so an agent can handle the case it did not name. What a rule defines, such as the crate's entry points or a layer's own files, is written in the rule.
- **One incident makes a trap or a comment, not a rule.** A rule needs a failure it would have prevented.
- **Breaking a rule.** Only a structure rule may be broken, never one of `AGENTS.md`'s limits. It takes the user's approval and a reason that would hold for every case like it. Mark the spot with a comment that opens `Rule exception:` and names the rule and the reason. If a check blocks it, stop instead of bypassing the check. Straight after the task, reword the rule to cover the case as a general statement, show the user the wording, and change the rule, its check and the check's fixtures together in a commit of their own. Then remove the comment. A reason that fits one spot only is not good enough, so change the code to fit the rule.
- **Remove as much as you add.** The root `AGENTS.md` is the one file every agent is sure to have, so it stays near 1,250 words.
- **A stale fact is not a rule change.** Fix it where you find it.
