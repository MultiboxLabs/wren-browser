# The renderer

The React interface at `wren://`, styled with Tailwind CSS, rendered in Wren Runtime's web views. [AGENTS.md](../../AGENTS.md) has the project's rules, and [.agent/traps.md](../../.agent/traps.md) lists non-obvious UI failure modes.

## Layout

| Path          | What lives there                                                                                                                                                                                                                                                                                     |
| ------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `pages/`      | One folder per `wren://` entry (`ui`, `settings`, `onboarding`, `migrate`, `design`, `game`). Each `main.tsx` mounts through `boot` (`boot.tsx`) and pairs with a `Page` entry in `src/main/pages/mod.rs`                                                                                            |
| `components/` | Feature UI (`sidebar/`, `omnibox/`, `address/`, `downloads/`, `peek/`, `library/`, `settings/`, `tab-switcher/`, `theme-picker/`). Shared primitives live in `components/ui/`                                                                                                                        |
| `state/`      | Window and sidebar state (`browser.tsx`, `tabs.ts`, `space.tsx`, `pins.tsx`, `settings.ts`, `shortcuts.ts`, `downloads.tsx`)                                                                                                                                                                         |
| `ipc/`        | Renderer side of main-process calls (`wren.invoke` / `wren.on`, and `tabPage` for tab pages like `wren://migrate`), re-exported from `ipc/index.ts`. Each file pairs with `src/main/ipc/` and imports payload types from `types.generated.ts` (generated from `src/main/` by `scripts/ipc-types.ts`) |
| `perf/`       | Sidebar performance budgets (`budgets.ts`), still scenes, frame/render counters (`bun run test:perf`) and lazy run launcher (`mount.tsx`)                                                                                                                                                            |
| `e2e/`        | Scenario-based end-to-end test suite (`runner.tsx`, `catalog.ts`, `harness.ts`, `scenarios/`) for `bun run test:e2e` and `bun run test:drags`; lazy-loaded in Dev and omitted from release channel builds                                                                                            |
| `utils/`      | Shared helpers: class merging (`cn.ts`), colours, themes, springs/motion, shortcuts, URLs and bangs                                                                                                                                                                                                  |

Root files: `boot.tsx` sets `data-platform` and `data-system-scheme` and shows the window on uncaught errors, `index.css` holds design tokens and light/dark scheme rules, `strings.ts` is generated from `src/strings/en/` by `scripts/strings.ts`, and `wren-view.d.ts` types `<wren-view>`.

## Rules

- **Import by `@/` across folders.** Use `@/` for anything outside the file's own folder and `./` within it, never `../`. `scripts/check-boundaries.ts` enforces this in `bun run check`.
- **Keep Radix UI in `components/ui/`.** Never import `radix-ui` from anywhere else. Use or add a wrapper there (`scripts/check-boundaries.ts` enforces this).
- **Keep tab updates off a single React context.** `state/tabs.ts` (`TabsStore`) and `state/browser.tsx` use `useSyncExternalStore` with per-tab and per-selection subscriptions so 200-tab updates re-render only the changed rows.
- **Keep sidebar and state React Compiler clean.** Every file in `components/sidebar/` and `state/` must compile with zero React Compiler skips (`scripts/check-compiler.ts` fails `bun run check` on any skip).
- **Read UI text by full path.** Import `strings` from `@/strings` and read `strings.file.group.key` directly without destructuring so `scripts/strings.ts` sees every key.
- **Import IPC payload types from `types.generated.ts`.** Rust owns IPC struct and enum shapes; `bun run codegen:ipc` (`scripts/ipc-types.ts`) generates `src/renderer/ipc/types.generated.ts` (also run by `bun run codegen`, `bun run check`, `bun run dev` and `bun run build`). Re-export those types from `src/renderer/ipc/*.ts` and check structured request payloads with `satisfies` instead of hand-mirroring fields.
- **Follow the UI traps.** Floating surfaces over a window use `data-scheme="system"`, popover triggers keep resting bounds via `Button` / `restingBox` (`components/ui/press.ts`), and local `z-index` stacks put `isolate` on their container ([.agent/traps.md](../../.agent/traps.md#renderer-and-ui)).
