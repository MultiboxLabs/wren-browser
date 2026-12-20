---
name: structure-review
description: Read a change as a second reader and report where its structure breaks Wren Browser's READMEs. Look for a piece with no home, a second copy, a path a changed design left behind, a stub that answers falsely, and a rule reworded to fit the code. Use before committing a change that adds a main-process file, a State field or a call between folders, and after a design changes. Not for style, behaviour or bug review.
---

# Structure review

A second reader catches what an author's own read misses, because the author knows why each piece is where it is. The reader does not, and must find the reason in a README.

## If you wrote the change

Ask the user before spawning a reader, as it costs money. Use a different model from your own. Give it the task as the user gave it, the plan's decisions and "Where it lands", and the commit the work started from. Give it none of your reasoning and no summary of the change. A reader that returns "no defects" with nothing else has not done the job: send it back.

## If you are the reader

You did not write this change. Read only: fix nothing, and run nothing that builds or launches Wren.

1. **See the whole change.** Run `git status -uall` and `git diff <base>`, and read every new and untracked file in full. A new file never shows in a plain `git diff`.
2. **Read the rules it falls under.** `src/main/README.md` and the README of each folder the change touches, and `src/renderer/README.md` if it touches the renderer.
3. **Answer each question,** with a path and line for every claim.
   - **Home.** For each new or moved file, `State` field and call between folders: which README line gives it its home? Where none does, say so.
   - **Copies.** Is anything a second hand-kept copy of a menu, a table, a rule or a piece of state that already lives elsewhere, Wren Runtime included? Name both. Derived means a change to the source shows here with no edit. For anything edited by hand when the source changes, say whether a test fails when the two drift.
   - **Leftovers.** Did the design change along the way, in its caller, its transport or its platform? What did the earlier design leave behind?
   - **Honest answers.** Does any stub, fallback or default answer something false, or report a state it cannot see?
   - **Workarounds.** Does anything guard or buffer around what Wren Runtime could tell or do?
   - **Bent rules.** Was a rule, a README or a check changed to fit the code? Quote it before and after.
   - **Platforms.** Which platforms compile this code, on which were the checks run, and what does the change silence (`allow`, `expect`, an empty `catch`)?

## Report

Findings first, the worst first. Each has a path and line, what is wrong, and the README line it breaks. Then one line for each question you checked and found sound, saying what you read to decide. Leave out praise, a verdict and a summary of the change.
