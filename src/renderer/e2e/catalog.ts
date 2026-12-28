// Shared catalog of E2E scenarios, imported by both `scripts/e2e.ts` (for
// --list and CLI validation) and `src/renderer/e2e/runner.tsx`. Keep this file
// free of DOM, React or IPC imports so Bun can load it outside the renderer.

export const SCENARIOS = [
  {
    name: "peeks",
    description: "Opening peeks from pins, back-tab state, closing, expanding to tab and splitting"
  },
  {
    name: "spaces",
    description: "Creating, switching, renaming and deleting spaces with isolated tabs and pins"
  },
  {
    name: "omnibox-find",
    description: "Omnibox open-tab/bang queries, New Tab close without reopening, and find-in-page"
  },
  {
    name: "downloads",
    description: "Real downloads, progress indicator, shelf and download history"
  },
  {
    name: "window",
    description: "Maximising and restoring the window, and what the app says of it"
  },
  {
    name: "layouts",
    description: "Switching Layout Mode with no page reloaded, and a stack's rows, moves, widths and margins"
  },
  // TODO(Wren Runtime): the last, as after it pages opened may go on saying
  // that they load, and any order does once an update of the runtime mends it.
  {
    name: "sidebar-drags",
    description: "Sidebar drags, menus, multi-select, folders, favourites and cross-space moves"
  }
] as const;

export type ScenarioName = (typeof SCENARIOS)[number]["name"];
