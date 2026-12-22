# Auto-hide the window's top bar

A record of a completed plan. On Windows, Auto-Hide Window Top Bar in Appearance gives the page the top bar's room. Wren's own buttons go in the sidebar's top row, docked and floating, and the window's buttons come out as its top edge is pointed at. `git log -p -- .agent/plans/auto-hide-top-bar.md` has the plan itself.

- **Commits.** `410c109c` (shared hover and buttons), `3b03adfe` (the feature), `05f8a371` (the cards make way), `e35b22b2` and `63e910ad` (when it comes out), and the tidying commit that added this record.
- **Settled.**
  1. The bar is part of the window, not a panel over the page. A panel with a tint, an edge and a shadow was turned down, and so was a `clip-path` over the cards, which cut their shadows.
  2. The page goes down with its card at the size it has, its bottom clipped, so it is never laid out again. Keeping its place, with its top clipped, was built first.
  3. The app watches the pointer, as Windows lays its resize edge and Snap Layouts' overlay over the page. One type, `EdgeHover`, does it for the sidebar and the bar.
  4. The bar comes out at once, from 10px above the window too. A 50ms wait was tried and turned down. A held button never brings it out, so a dragged tab or a selection doesn't move the page.
  5. The bar starts right of the sidebar, which has a row of its own at that height.
- **Verified and deferred.** Checks and unit tests passed on the Mac, and the user approved the look. The page was driven in headless Chrome, drawn as Windows, where no page changed size in any frame. Not done: `bun run check` and `bun run test:cargo` on Windows, and a try there of Snap Layouts, whose flyout may close as the pointer leaves the bar for it. If it does, the bar has to stay out while the flyout is up, in `platform/windows/window/`.
