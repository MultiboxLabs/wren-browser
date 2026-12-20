# Plans

Living plans for `Plan` and `Iterative` work live here as `<name>.md` and are committed to the repository. Only legacy plans in `old/` are gitignored. Never put secrets, personal paths, machine details or closed-source Wren Runtime internals in a plan. See [workflow.md](../workflow.md) for when to write a plan, how to get approval and how to keep a plan updated as you work.

## What goes in a plan

Write for an agent resuming after compaction with only the plan and the code.

- **Progress and current state.** Put this at the top and update it after every stage, commit or decision change. Include status (`proposed`, `approved`, `in progress`, `completed` or `rejected`), completed commits, settled decisions and the exact next step.
- **Goal and non-goals.** State what happens today, what changes after and what stays out of scope.
- **Read first.** Name the key files and what each holds today.
- **Decisions.** List only choices that need the user's input or carry real trade-offs. Number each one and recommend an answer with its reason. A design that changes a structure rule in a folder's `README.md` names the rule and its new wording as a decision.
- **Where it lands.** Name the part or layer for each new file, `State` field, and call between parts or layers, with the reason, checked against `src/main/README.md` or `src/renderer/README.md`. Re-check it whenever a decision changes, as a new design can move where code belongs.
- **Stages or rounds.** Use natural milestones for `Plan` mode, or numbered slices with hypotheses and findings for `Iterative` mode.
- **Verification.** Name the checks (`bun run check`, `bun run test:cargo`, `bun run test:e2e`, `bun run test:perf`) and what the user should try in `Wren.app`.

Start work only once the user approves a plan. When an item is finished, update `Progress and current state` to its final state and move the file into `.agent/plans/completed/`.

## `Plan` mode example

```markdown
# Mute indicator on space icons

## Progress and current state

- **Status.** proposed
- **Completed commits.** none yet
- **Next step.** Stage 1 after approval

## Goal and non-goals

Today a space playing sound shows its speaker icon only on the tab row inside that space. After this change, the space's button in the switcher shows an audio dot while any tab in that space is audible. Non-goal: muting a whole space from the switcher.

## Read first

- `src/main/ipc/tabs.rs`: sends each tab's `audible` and `muted` fields.
- `src/renderer/state/tabs.ts`: keeps every space's tabs in `TabsStore`.
- `src/renderer/components/sidebar/space-switcher.tsx`: renders each space's switcher button.

## Decisions

1. **Muted tabs.** Show the dot only when `audible && !muted`, or whenever `audible` is true? **Recommendation.** `audible && !muted`, so a muted space stops asking for attention.

## Where it lands

- Whether a space is audible: `TabsStore` in `src/renderer/state/tabs.ts`, which already holds every space's tabs. The main process sends nothing new.
- The dot: `space-switcher.tsx`, which draws each button.

## Stages

1. Derive per-space audible state in `TabsStore` with a narrow subscription so other switcher buttons don't re-render.
2. Draw the indicator in `space-switcher.tsx` and update strings if tooltips change.

## Verification

- `bun run check` and `bun run format`.
- User check in `Wren.app`: play audio in a background space, confirm the dot appears, mute the tab, confirm it clears.
```

## `Iterative` mode example

```markdown
# Sidebar folder spring feel

## Progress and current state

- **Status.** round 1 ready
- **Completed commits.** none yet
- **Next step.** Try round 1 curve in `folder.tsx` and review recording with user

## Goal

Make folder open and close motion match the sidebar's row settle feel without dropping frames at 200 tabs.

## Open questions

- Does height animation drop frames when a folder holds 30 pins?
- Should child rows fade in together or stagger slightly?

## Where it lands

- The curve: the shared spring preset in `src/renderer/utils/motion.ts`, not a value of the folder's own.

## Round 1

- **Slice.** Switch folder expansion to the shared spring preset in `src/renderer/utils/motion.ts` and keep work uncommitted while tuning.
- **Findings.** (filled in after user review)
```
