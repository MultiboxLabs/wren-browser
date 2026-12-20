# Agent rules rewrite

A record of a completed plan. After an earlier rewrite of the agent rules, agents put Windows code in the wrong owners and left a replaced design behind. A council of four models went through the rules, the sessions and the code, and the rules were rewritten from what it found. `git log -p -- .agent/plans/completed/agent-rules-rewrite.md` has the plan itself.

- **Commits.** `7399475f` (the plan), `7ba5633a` `chore: make the boundary check catch what it missed`, `0aff10df` `chore: fail the check on unused locals`, `3a4c3697` `chore: rewrite the agent rules`, `68194f8b` `chore: shrink the completed plans to records`.
- **Settled.**
  1. The root `AGENTS.md` is the one file sure to reach every agent, so it says what good work is, where code goes and what the limits are, in about 1,250 words. `.agent/workflow.md` has the rest of how to work.
  2. Folder rules stay `README.md`, as people read them too. `src/main/AGENTS.md` only points at them, because Devin hands an agent a nested `AGENTS.md` and Antigravity hands it nothing.
  3. Skills live in `.agents/skills/`, which Antigravity and Devin both list, and `.claude/skills` is a link to it.
  4. A rule changes in its own commit. Breaking one takes the user's approval and a reason that holds for every case like it, and the rule is then reworded to fit.
  5. A commit message is a short subject, with a sentence or two of description when the reason isn't plain from it.
  6. In `platform/`, a thing more than one platform has gets one name, and a hook only one platform has keeps that platform's prefix.
  7. What agents learn goes in the repository, not in one tool's private memory.
- **The experiment.** Four runs of one small task, by two models under the old rules and the new, all ended with working, rightly placed code, so it could not show that the new rules prevent the failure. Under the new rules both models read more of the folders' rules before editing, and read the whole change against them after.
- **Deferred.** `bun run test:e2e` and `bun run test:perf` stay ask-first until the app they open stops coming to the front. Its launch and its closing windows no longer bring it forward (`e5afec35`). It still comes forward when a tab is reopened or moved into a space that is not showing: a trace showed none of Wren's own code asking, and macOS activating the app from inside Wren Runtime, so that needs a Wren Runtime change or a way to refuse it. The second reader (`.agents/skills/structure-review/`) is untried, as the user declined its trial. The first session review (`.agents/skills/session-review/`) is due after the next large item. Left alone, as they work today: one place that reports failed page calls, the platform styles' hand-kept specificity, and the menu popup's call into the core.
