---
name: pr-description
description: Write a pull request's description for the current branch, as a short summary for the people who use Wren followed by what the branch adds, changes, removes and fixes. Use when the user asks for a PR description, a pull request body, a summary of a branch or its changes, or a list of what a branch added, removed or changed. Not for commit messages or release notes, which the writing skill covers.
---

# PR descriptions

A description has two parts: a short paragraph for the people who use Wren, then what changed, for the people who review the code. `example.md` is one the user was happy with. Aim for something that feels like it, in shape, length and tone, but write for the branch in front of you rather than filling in its template. A small fix might need two sentences and one list. A big feature might need more groups than the example has.

## Writing one

1. **Read the whole branch against `main`,** since the description covers what merging it would change, not each commit along the way.

   ```sh
   base=$(git merge-base main HEAD)
   git log --oneline $base..HEAD
   git diff $base --stat
   git diff $base
   ```

   Something the branch adds and later undoes doesn't need a mention, and something it renames goes under its final name.

2. **Write the summary,** then **the changes,** as described below.
3. **Check the facts against the code,** such as counts, names, keys, labels and paths. Reviewers trust the description, so a wrong detail misleads them.
4. **Give it in your reply as Markdown, ready to copy.** Don't create or edit the pull request on GitHub unless the user asks.

## The summary

Say what the PR adds or changes, for someone who uses Wren and has never seen the code. Start with what it brings, such as "This adds…" or "This moves…", rather than "X now works", which reads as a fix to something already there. Give the gist in a few sentences: the feature, what someone can do with it, and the one or two things they'd notice next. Leave counts, edge cases and internals to the lists, and keep code names out of it. Use the names the UI uses, such as Settings, the Library and a space.

## The changes

The example sorts them under `## Added`, `## Changed`, `## Removed` and `## Fixed`. That's a good default, but use whatever headings and groups make the branch easiest to review, and leave out any that would be empty. Things that worked well in the example:

- **A bold lead-in on each bullet** that says what changed by itself, followed by a plain sentence with the detail.
- **Bold subheadings in a long section,** with what people see first and the code behind it after, such as reusable components or the main process.
- **Behaviour first, in user terms,** then the code name if a reviewer needs it, in backticks, with a short path when the name alone won't find the file.
- **Under Removed, what a reviewer would look for and not find,** such as a deleted file, a renamed prop or a workaround taken out, and where it went.

Follow the `writing` skill for the wording.
