# Design system: one control for each job

- **Status:** completed on 28 December 2026, in the commits from "keep a disabled solid button's label readable" to "lay the design page out as a reference to the whole design system". The look was kept: this was a second version, not a new design.
- **What changed:** faint text and icons are readable, and text sizes, corners and durations come from the theme. `Button` has eight variants. `SearchField`, `RadioGroup`, `OptionCard`, `OptionRow`, `Segmented` and `ListRow` replaced controls written by hand. `wren://design` shows all of it, and `design.test.ts` fails when a shared control or a name of the theme is missing.
- **The rule:** outside `components/ui/`, no control is written by hand and no size is a one-off. `bun run check` enforces it, and `STANDS_ALONE` in `scripts/check/boundary-rules.ts` lists the 20 exceptions with their reasons.
- **Settled with the user:** a raised button's hover and press are neutral greys, as tinted with the space's colour they looked wrong. Rows keep their look. A popover has an arrow by default on macOS and none on Windows. A new space's theme picker opens where an edited one's does. `Notes` is the media player's, so the design page leaves it out.
- **How it was checked:** `bun run check` and `bun run test:ts` on this Mac, and the pages in headless Chrome with stand-ins for the app.
- **Left:** `bun run test:e2e` and `bun run test:perf` were not run, which the user chose, though the sidebar's rows changed. Nobody has looked at it on Windows.
