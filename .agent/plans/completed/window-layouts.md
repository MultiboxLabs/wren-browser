# Window layouts that can be added to

A record of a completed plan. A new Layout Mode says what it has in one table and where its pages go in one shape, and nothing else asks which layout it is. `db70b7c2` settled the canvas's left side, `0e5d8145` brought the tables and the placement, and the commit with this record the `layouts` live test.

- **Settled.**
  1. A slot goes by its `Placement` alone (`components/tab-view/placement.ts`). A split and a canvas each work out their own, and a new layout is another source of them.
  2. The renderer's table is in `state/layout-mode.ts`, and the main process's in `src/main/windows/layout.rs`. Each has only what its side goes by, and neither compiles with a layout left out.
  3. A stack always has its window margins, whatever Window Margins says. The user's.
  4. Toggle Sidebar, Toggle Address Bar and Downloads are greyed out with no sidebar, and their keys go on to the page. The user turned down having Toggle Address Bar hide the bars in a stack.
- **Verified.** Checks, unit tests and the `layouts` scenario on macOS. The old and new page views gave the same HTML in 59 Vertical and 24 Stack states. Not compiled on Windows.
- **Deferred.** Moving tabs between rows, and pins, folders and groups in a stack. No structure review was run.
