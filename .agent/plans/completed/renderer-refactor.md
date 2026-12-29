# Renderer refactor: one owner for each thing

- **Status:** completed on 28 December 2026, in `c80d710f` to `816cf3e5`, after [renderer-layout.md](renderer-layout.md).
- **What changed:** eleven faults fixed first, each in its own commit. Then each value the app keeps has one owner in the page (`stores/app-value.ts`, `stores/app-list.ts`), the folders import one way and a check says so, and the sidebar, the omnibox's field, the Library, page info and the tab view are split, their rules plain functions with tests. React Compiler compiles every feature, control, store and hook.
- **Settled with the user:** a folded folder's menu searches the live title and the kept one. Boosts are gone from the interface, and their name in the analytics of `src/main/` stays. Unmerged branches were not waited for.
- **Verified on macOS:** `bun run check`, 358 unit tests, `test:cargo`, and all 236 end-to-end checks in one run. Screens of the built pages were the same bytes as before in headless Chrome, with a stand-in for the app.
- **Performance:** the original and the new build in turns, three runs each, on a Mac with other work on it. Selecting a tab is the same (10.6 to 13.1 ms p50 before, 10.7 to 11.2 after). Frames dropped while gliding overlap, 18 to 28 of some 1,215 before and 14 to 42 after, so a small loss there is not ruled out.
- **Wren Runtime:** after the sidebar's drags, pages opened could go on saying that they load, so that scenario ran last and `resetWindow` didn't wait for a load. With Wren Runtime 0.9.1 it runs first again, and `resetWindow` waits.
- **Left:** nothing was compiled or seen on Windows. No structure review was run. The user has not yet tried it.
