---
name: session-review
description: Review finished agent sessions and the commits they made in Wren Browser, find where the rules failed the agents, and propose changes to AGENTS.md, .agent/workflow.md, .agent/traps.md and the READMEs. Use after a large item lands, or when the user asks why agents went wrong. Not for reviewing code or a single diff.
---

# Session review

The rules are worth what agents do with them. This review reads what agents did, and changes a rule only where the evidence says the rule was the cause.

## 1. Gather

- **The commits.** `git log --stat` since the last review, and what changed in `AGENTS.md`, `.agent/` and the READMEs.
- **The sessions.** `bb thread list`, then `bb thread log <id> --all --format minimal` for what was said and `--format verbose` for what was read and run. Other tools keep their own session files. Pull out the user's messages and the agent's summaries with a short script instead of reading a large log raw.
- **Private memory.** Look in each provider's memory folder for this project. A rule that lives only there reaches one tool's agents and no others.
- **The documents as they stand,** so you propose nothing they already say.

## 2. Look for

- **Where the user stepped in.** A correction, a reminder of a rule that exists, a request to stop or clean up.
- **What the agent read before it wrote.** Did it open the README of each folder it changed? If a rule was never in its context, the wording is not the problem.
- **Design changes.** Where the caller, the transport or the platform changed, and what was left behind.
- **Rules changed in the middle of a task,** work reversed within the hour, and a check edited to pass.
- **What worked.** Name the rules that held, so they are kept.

## 3. Filter

- **Fix delivery before wording.** A rule nobody read needs a better place, not more words.
- **One incident makes a trap or a comment, not a rule.** A rule needs a failure it would have prevented, named by commit.
- **Verified causes only.** Write no guess into a document.
- **Remove as much as you add,** and keep `AGENTS.md` near its budget.
- **Keep machine details out.** Transcripts and `.agent/local/notes.md` hold host names, user names and paths. None of it goes into a tracked file.

## 4. Propose, then apply

1. Give the user the findings, each with its evidence, and the exact wording of every change, file by file. Say which rules held.
2. Wait for approval.
3. Apply the changes in a commit of their own, with nothing else in it, after `bun run format`.
