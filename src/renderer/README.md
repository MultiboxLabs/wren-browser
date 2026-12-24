# The renderer

The React interface at `wren://`, styled with Tailwind CSS, rendered in Wren Runtime's web views. [AGENTS.md](../../AGENTS.md) has the project's rules, and [.agent/traps.md](../../.agent/traps.md) lists non-obvious UI failure modes.

## Layout

| Path          | What lives there                                                                                                                                                                                                                                                                                                              |
| ------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `pages/`      | One folder per `wren://` entry (`ui`, `settings`, `onboarding`, `migrate`, `design`, `game`). Each `main.tsx` mounts through `boot` (`boot.tsx`) and pairs with a `Page` entry in `src/main/pages/mod.rs`                                                                                                                     |
| `components/` | Feature UI (`sidebar/`, `omnibox/`, `address/`, `downloads/`, `peek/`, `library/`, `settings/`, `tab-switcher/`, `theme-picker/`). Shared primitives live in `components/ui/`. In `sidebar/`, `rows/` draws the list's rows, `drag/` carries and lands its items, and `spaces/` is the space switcher and a space's own forms |
| `state/`      | Window and sidebar state (`browser.tsx`, `tabs.ts`, `space.tsx`, `pins.tsx`, `settings.ts`, `shortcuts.ts`, `downloads.tsx`)                                                                                                                                                                                                  |
| `ipc/`        | Renderer side of main-process calls (`wren.invoke` / `wren.on`, and `tabPage` for tab pages like `wren://migrate`), re-exported from `ipc/index.ts`. Each file pairs with `src/main/ipc/`                                                                                                                                     |
| `perf/`       | Sidebar performance budgets (`budgets.ts`), still scenes, frame/render counters (`bun run test:perf`) and lazy run launcher (`mount.tsx`)                                                                                                                                                                                     |
| `e2e/`        | End-to-end test suite (`runner.tsx`, `catalog.ts`, `harness.ts`, `scenarios/`) for `bun run test:e2e`, and the website's screenshots (`shots/`) for `bun run shots`; lazy-loaded in Dev, not in releases                                                                                                                      |
| `utils/`      | Shared helpers: class merging (`cn.ts`), colours, themes, springs/motion, shortcuts, URLs and bangs                                                                                                                                                                                                                           |

Root files: `boot.tsx` sets `data-platform` and `data-system-scheme` and shows the window on uncaught errors, `index.css` holds design tokens and light/dark scheme rules, `strings.ts` is generated from `src/strings/en/` by `scripts/generate/strings.ts`, and `wren-view.d.ts` types `<wren-view>`.

## Rules

- **Look like the platform.** Match each platform's own look and behaviour, in the renderer wherever that works, since one renderer serves every platform.
- **Import by `@/` across folders.** Use `@/` for anything outside the file's own folder and `./` within it, never `../`. `scripts/check/boundaries.ts` enforces this in `bun run check`.
- **Keep Radix UI in `components/ui/`.** Never import `radix-ui` from anywhere else. Use or add a wrapper there (`scripts/check/boundaries.ts` enforces this).
- **Keep tab updates off a single React context.** `state/tabs.ts` (`TabsStore`) and `state/browser.tsx` use `useSyncExternalStore` with per-tab and per-selection subscriptions so 200-tab updates re-render only the changed rows.
- **Keep sidebar and state React Compiler clean.** Every file in `components/sidebar/` and `state/` must compile with zero React Compiler skips (`scripts/check/compiler.ts` fails `bun run check` on any skip).
- **Read UI text by full path.** Import `strings` from `@/strings` and read `strings.file.group.key` directly without destructuring so `scripts/generate/strings.ts` sees every key.
- **Ask which platform this is only through `@/utils/platform`.** Its helpers take a platform for tests, and a new platform then changes one file.
- **A call to the app that fails shows in the console.** An empty `.catch` hides a failure in the main process, so never write one. Today a call site that catches passes `logFailure` (`@/utils/log`), and one that expects a failure handles it and says why. A promise that is no call to the app, such as an animation's `finished` or an image's `decode()`, may be let go.
- **Keep each platform's styles in a file of its own.** A component's `<name>.css` holds what every platform shares, and `<name>.mac.css` and `<name>.windows.css` what differs, imported after it in `index.css`. Every rule in a platform's file names its platform, so none meets another platform's rule.
- **Follow the UI traps.** Floating surfaces over a window use `data-scheme="system"`, popover triggers keep resting bounds via `Button` / `restingBox` (`components/ui/press.ts`), and local `z-index` stacks put `isolate` on their container ([.agent/traps.md](../../.agent/traps.md#renderer-and-ui)).
