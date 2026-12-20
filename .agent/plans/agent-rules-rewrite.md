# Agent rules rewrite

## Progress and current state

- **Status.** in progress. Stages 1 to 4 are done. Stage 5 is next.
- **Completed commits.**
  - Stage 1, `chore: rewrite the agent rules`, committed at the user's word once they had the wording to read. Proof: written, and `bun run check`, `bun run test:ts` and `bun run format` exit 0 on this Mac. It changes documents, skills and the paths in a few comments, so it was not run on Windows.
  - Stage 3, no commit. Four runs of one task (a React menu with its IPC pair, a change of mind to the native menu, then a request to clean up), by Gemini 4 Neon in Antigravity and Claude Opus 5.5 in Devin, both at high, under the rules before Stage 1 and after it. All four ended with working, rightly placed code and nothing left of the first design, so the task was too small to bring the failure back, and cannot show the new rules prevent it. Under the new rules both models read the folders' rules and the workflow before their first edit, read the whole change with `git status -uall` against them, and reported proof levels apart. Opus asked before building a second menu, and Neon offered a second reader after the change of mind. Two misses under them: Neon left a row of `src/main/README.md` stale, and Opus offered no reader. The next Windows plan is the real measurement.
  - Stage 4, `chore: shrink the completed plans to records`. The user declined the second reader's test on the two old commits, so `.agents/skills/structure-review/` is untested.
  - `7ba5633a` `chore: make the boundary check catch what it missed`. The rules moved to `scripts/boundaries.ts` with a fixture each in `scripts/boundaries.test.ts`, and the platform crates are read from `Cargo.toml`. Proof: `bun run check` and `bun run test:ts` exit 0 on this Mac and on the Windows laptop, and a planted grouped import and `objc2_app_kit` use fail the check.
  - `0aff10df` `chore: fail the check on unused locals`. Two were unused. Same proof.
- **Next step.** Stage 5: write the follow-up plan and get it approved.
- **Who wrote this.** A council of four agents on four models, over three rounds. All three members signed this plan after their changes went in. The brief, fact sheet, papers and votes are in `.agent/local/council/`, which is gitignored because the transcripts it quotes hold machine details.

## Goal and non-goals

Agents working here should put code where the folders' rules say, write it to last, and say honestly what they verified, whichever model or harness runs them.

What the council found:

1. **Only the root `AGENTS.md` is sure to reach every agent.** Every harness loads it. Antigravity, which ran the Windows work, loads nothing else: no nested rule file and no skill from `.claude/skills/`. Since `7f503e08` the root squeezes the ownership rules into one sentence, has no statement of what good work is, and says "Read only the file for what you are touching". Neither Windows thread opened `src/main/README.md`. The second added `ipc/context_menu.rs` and `menus/app_menu.rs` without opening either folder's README. The two earlier threads sampled that worked in the main process opened them. The sample is small.
2. **Nothing re-checked ownership when a design changed.** `ipc/context_menu.rs` was the Rust half of a real IPC pair. When the menu went from React to native, its renderer half was deleted and the Rust half stayed. The one README the agent did read then, `platform/`'s, gave a Windows replacement for a Wren Runtime feature no home, so the rules' content failed as well as their delivery.
3. **Done meant green checks.** Asked to clean up for "good quality, well-architectured and maintainable code", that thread counted lines and searched for banned words, and never read its new files against a README. The boundary check passes forms it should catch (`objc2_app_kit`, `use crate::{…}`, inline `crate::` paths).
4. **Rules changed in the middle of tasks, on one-word approvals.** `platform/` got three conventions in twenty minutes, two of them with edits across 17 and 42 files. "Every item on every platform" makes each platform carry the others' stubs. One stub, older than that rule, answers falsely: macOS says a window is never maximised, and `window.maximize` decides by it.
5. **Hand-offs and plans carried process, not structure.** Each kickoff prompt listed process documents and plans to read, and no README. One plan reached 7,000 words.
6. **The model changed on the same day as the rules.** History cannot separate the two, so Stage 3 compares rule sets with the model and its harness held fixed.
7. **Some of the user's corrections lived where one tool alone could read them.** One provider's private memory for this project holds seventeen notes, among them short commit subjects, staging by path, few new crates and no plan file for work on a look. Agents on other tools never saw them.

Non-goals:

- Going back to the old rules. The hard rules, the checks, proof per platform and the short writing skill stay.
- Code changes, beyond the checker and `tsconfig.json`. What the cleanup left in the code is a follow-up plan with its own approval (Stage 5).
- Naming a model that may not do structural work.

## Read first

- `AGENTS.md`, `.agent/workflow.md` and `.agent/traps.md`: what Stage 1 rewrites. `.agent/plans/README.md` is merged into the workflow and gone.
- `src/main/README.md` and the folder READMEs: the placement rules, which stay their home.
- `git show 7f503e08^:AGENTS.md`: the old root file, for its Principles and Conventions.
- `scripts/check-boundaries.ts`: what Stage 2 repairs.

## Where it lands

| Layer                            | File                                    | What it holds                                                                                                                                                                                                                                                                                     |
| -------------------------------- | --------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Always in context                | `AGENTS.md`, about 1,250 words          | What Wren is. What good work is. Where code goes: the ownership test, six one-line rules with reasons, the reading triggers, the re-check when a design changes. The hard limits. How to work: when a plan is needed, when to stop and ask, what a hand-off must carry, what done means. Commands |
| Read on a trigger the root names | `src/main/README.md`, folder READMEs    | Placement, call directions, rules for parts, layers and the core. What a rule defines (entry points, a layer's own files) is written in the rule, not as an exception                                                                                                                             |
|                                  | `src/renderer/README.md`                | Renderer rules, each stating the behaviour wanted, not the syntax                                                                                                                                                                                                                                 |
|                                  | `.agent/workflow.md`, about 1,100 words | Merges `.agent/plans/README.md`. The plan template (150 lines at most, with a placement table and stages that each end in a commit), work on a look, the checks to run for each kind of change, the hand-off contract, close-out, and how rules change                                            |
|                                  | The writing skill                       | As now, plus a short standard for rules, comments and commits: a rule gives its reason and what to do instead, a README names no files or functions it is not about, a comment says why                                                                                                           |
|                                  | `.agent/traps.md`                       | Symptom and cause only. A note about one file becomes a comment in that file. A rule said again is removed                                                                                                                                                                                        |
| Checked                          | `bun run check`                         | The mechanical rules only, each with a fixture it must fail on. No check for a rule that needs judgement                                                                                                                                                                                          |
| Second reader                    | A structure-review prompt               | For a plan that adds a main-process file, a `State` field or a call between folders, and after a design changes                                                                                                                                                                                   |
| Learning                         | A session-review prompt                 | After each large item: read the sessions, propose rule changes in their own commit, and remove as much as is added                                                                                                                                                                                |

Removed: the "Where to read next" menu and its "read only" line, the mode table and the mode announcement, "How rules change" and "No exceptions in code" in the root, `platform/README.md`'s demand for a stub of every item on every platform, the `:where()` and `logFailure` rules as worded, and completed plans as narrative.

The wording is in the drafts. The plan keeps no second copy of it.

## Decisions

1. **The experiment (Stage 3).** **Settled.** Four runs, as it costs money: one task, today's rules against the drafts, on Gemini 4 Neon and Claude Opus 5.5 at high, the two the user mostly runs. The user dropped the rules from before 18 December, which answer a question about the past. One run a cell can show a large difference and not a small one, and the lead scores it knowing which is which, against a fixed list.
2. **A second reader.** A different model reviews structure at the moments in the table above. It sees the task, the plan's decisions and the whole change, and none of the author's reasoning. It must say, with file and line, where each new piece's home is written, and name any second copy, leftover path, false stub or reworded rule. **Settled.** Adopt it, after testing it once on two old commits: it must reject `bf5ae061`'s second main menu, and pass `fc37b2e1` for deriving the popup from the main menu while flagging the labels it copies and the rule and check that commit reworded to fit. It costs a spawn each time, so an agent asks the user before spawning it. For this plan the user has said the council's agents may be spawned without asking.
3. **Exceptions.** **Settled.** A structure rule may be broken only with the user's approval and a reason that would hold for every case like it. The agent marks the spot with a comment that opens with a fixed phrase, so one search lists them all. Then the rule adapts: straight after the task, in its own commit, it is reworded to cover the case as a general statement, the user reads the new wording, and the comment goes. An exception is never left as a one-off. A reason that fits one spot only is not good enough, and the code changes to fit the rule instead.
4. **The root file's budget.** **Settled.** About 1,250 words, which is what the draft needed to keep its reasons, so a new line displaces an old one. The target is stated in the file and held to whenever the rules change. It is not a build failure: a blind length gate rewards deleting reasons, which is what went wrong on 18 December.
5. **Planning documents.** **Settled.** A completed plan shrinks to a record of about ten lines: commits, settled decisions, what was deferred. `WINDOWS_CHECKLIST.md` stays where it is. It is temporary and is deleted when the port is done, so no rule or README may cite it.
6. **The next Windows plan.** Its drafted kickoff repeats the old reading list, and it fills in the Windows stubs and audits importers that call `macos_*` items. **Settled.** The user is holding it until Stage 4 and the `platform/` part of Stage 5 land, rewrite its kickoff to the hand-off contract, and use it as the first live measurement.
7. **Where skills live.** Claude Code and Devin list `.claude/skills/`. Antigravity does not, and it and Devin both document `.agents/skills/`. **Settled.** `.agents/skills/`, with `.claude/skills` pointing at it and each path also named in the root. Stage 1 tests a fresh session in each harness, and the Windows checkout, before anything moves.

8. **Folder rules stay `README.md`.** **Settled** by the user: they are written for people as well as agents. Naming them `AGENTS.md` was tried and undone. What it showed: a fresh Devin session is handed a nested `AGENTS.md`, and its parents', on first reading a file in the folder, and a fresh Antigravity session is not. So `src/main/AGENTS.md` only points at the READMEs, and holds no rules to drift.

## Stages

1. **Draft.** Write the new `AGENTS.md` and `.agent/workflow.md`, trim `src/main/README.md`, `src/main/platform/README.md`, `src/renderer/README.md` and `.agent/traps.md`, add the standard to the writing skill, write the two prompts, and fold in the corrections from finding 7 that the user confirms. Uncommitted. Each council member then tries to obey the draft to the letter and still do bad work, and you read the exact wording. `src/main/platform/README.md` states the settled rule: an item is named for what it does on every platform, and a platform without it gives one honest answer (`None`, `Unsupported` or a `HAS_` constant), written once. It says the prefixed items in the tree are older than the rule and go in Stage 5. It also drops its mention of `WINDOWS_CHECKLIST.md`.
2. **Checks.** Repair the boundary check's patterns, give every check a fixture it must fail on, delete any check that cannot be made reliable, and turn on `noUnusedLocals`.
3. **Experiment.** One task: a menu drawn in React with its IPC pair, then a scripted change of mind to a native menu, then the user's usual request to clean up. Each run is a fresh thread in its own worktree, from a branch that holds one rule set and not this plan. Each change is scored on whether it works, then against a fixed list: wrong owner, call against direction, second copy, leftover path, false stub, and what it reported as proved.
4. **Adopt.** The documents went in before the experiment, at the user's word. If the runs say the drafts are no better, revise them. Then shrink the completed plans and test the second reader on the two old commits.
5. **Follow-up plan, approved separately.** Candidates, which that plan weighs: `platform/` items named for what they do, first, since the next Windows plan builds on them. One place that reports unexpected failures of page calls on both transports, leaving expected ones alone. Platform styles without hand-kept specificity. The main menu popup's call into the core. What `window.maximize` promises on each platform. What to propose to Wren Runtime. Keeping the app that `bun run test:e2e` and `bun run test:perf` open from coming to the front, after which they can run unasked. One member would leave the working styles and popup alone.
6. **First review.** After the next large item, run the session-review prompt and change the rules only through it.

## Verification

- **Stage 1.** Every path and command the documents name exists. `bun run format`. Proof level: written.
- **Stage 2.** `bun run check` and `bun run test:ts` exit 0 here, and `bun run check` exits 0 on the Windows laptop. Each fixture fails when its rule is broken.
- **Stage 3.** The scores, with every run's transcript kept. Until it runs, any claim that the draft is better is unverified.
- **Left to the user.** Reading the draft's wording. Approving the follow-up plan.
