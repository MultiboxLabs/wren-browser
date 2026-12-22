# Auto-hide the window's top bar

## Progress and current state

- **Status:** in progress, approved. Both stages are committed: `410c109c` and `3b03adfe`. Two looks were turned down: a panel over the page, with a tint, an edge and a shadow, and a `clip-path` over the cards, which cut their shadows. The third, where the cards make way, is the one the user approved, in the `fix:` commit that updated this line. Checks and unit tests pass on the Mac, and the page was driven in headless Chrome, drawn as Windows, with its own pointer events in place of the app's.
- **Next step:** the checks on Windows, and the user's try there (Verification).

## Goal and non-goals

Today a browser window on Windows has a 40px bar across its top (`WindowsCaptionBar`): the Wren menu, the sidebar's button and Back, Forward and Reload at its left, and minimise, maximise and close at its right. The page is laid out below it.

With the setting on:

- **The bar takes no room.** The page moves up into it once, as the setting changes: to the 10px gap of Window Margins, or to the window's edge without them.
- **Its left buttons are the sidebar's top row,** docked and floating, as the toolbar is on macOS. They come and go with the floating sidebar.
- **Pointing at the window's top edge brings the bar out.** It expands down over the page to 40px, with minimise, maximise and close at its right, and the rest of it moves the window. It goes once the pointer leaves it.
- **The webpage never changes size as the bar comes or goes.** Its card's top goes down for the bar, and the page with it, its bottom clipped by the card. So the bar looks as the fixed one does: part of the window, not a panel over the page. The page kept its place too at first, with its top clipped, until the user chose to push it down.

Off, nothing changes. Not in scope: macOS, Mini Wren, the Settings and onboarding windows, a key that brings the bar out, and full screen, which has no bar today.

## Read first

- READMEs: `src/main/`, `src/main/windows/`, `src/main/sidebar/`, `src/main/ipc/`, `src/main/menus/`, `src/renderer/`.
- Renderer: `pages/ui/app.tsx`, `components/window-caption.tsx`, `components/window-controls.tsx`, `components/sidebar/{sidebar.tsx,motion.ts,hover.ts,presentation.ts}`, `components/library/library.tsx`, `state/margins.ts`.
- Main: `sidebar/hover.rs`, `ipc/{sidebar,window,menu}.rs`, `windows/open.rs`, `platform/windows/window/{caption,pointer}.rs`.

## Decisions

1. **Settled: Windows only.** The switch shows only where Wren draws the bar.
2. **The app watches the pointer, not the page.** Recommended. On Windows two transparent windows lie over the page, one along the top resize edge and one over Maximise (Snap Layouts). Both take the pointer from the page, so the page's own hover events would miss the edge and would close the bar as Maximise is pointed at. The floating sidebar's hover already works from the app and has the hysteresis this needs.
3. **That hover code moves from `sidebar/` to `windows/`.** Recommended. It becomes one type that a window holds twice, for the sidebar and for the bar. A second copy, or a bar that calls the sidebar's, is the alternative. `sidebar/README.md` and `windows/README.md` each change by the line that says who has it.
4. **The bar starts right of the sidebar, docked or floating.** The sidebar has its own row at that height, so pointing at Back must not bring the bar out over it. With the sidebar away, it starts at the window's left edge.

## Where it lands

| Piece                                                                 | Home                                                                      | Why there                                                                                                         |
| --------------------------------------------------------------------- | ------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------- |
| `EdgeHover`, `HoverRegions` (from `sidebar/hover.rs`, with its tests) | `src/main/windows/window/hover.rs`                                        | `windows/`: "What a window is and holds"                                                                          |
| `top_bar_hover`, beside `sidebar_hover`                               | `BrowserWindow`. No new `State` field                                     | The same line                                                                                                     |
| `window.setTopBarRegions`, `window.topBarHovered`                     | `ipc/window.rs` and `ipc/window.ts`                                       | An IPC pair, of the window's                                                                                      |
| `menu.showMainMenu` answers as the menu closes, not as it opens       | `ipc/menu.rs`, `menus/main_menu/popup.rs`                                 | The floating sidebar must stay out while the menu its button opened is up (`useHoldUntil`), as for an item's menu |
| `useEdgeHover`, which sends regions and follows the answer            | `src/renderer/state/edge-hover.ts`                                        | `state/`: window state. `sidebar/hover.ts` keeps only the sidebar's regions                                       |
| `useTopBar()`: `"none"` (macOS), `"fixed"` or `"autoHide"`            | `src/renderer/state/top-bar.ts`                                           | Beside `margins.ts`, and read once per window as it is                                                            |
| The Wren menu, the sidebar's button and navigation, as one component  | `components/window-caption.tsx`, used by the bar and by the sidebar's row | One source for the row in both places                                                                             |
| The bar that comes out                                                | `components/window-caption.tsx`                                           | It is the caption bar, drawn another way                                                                          |
| The bar's regions and its motion, with a test                         | `components/auto-hide-caption.ts`                                         | Beside the bar, as `sidebar/hover.ts` and `sidebar/motion.ts` are beside the sidebar                              |

`useTopBar()` is the one place that says whether the sidebar has a top row. `motion.ts`, `sidebar.tsx`, `address/field.tsx` and `app.tsx` ask it. What depends on the platform's own buttons (`useWindowButtons`, `--window-buttons`, the room for them in the Library's rail, and the strip at the top left that brings the sidebar out) asks the platform.

How the bar behaves:

- **Regions.** It comes out over the gap above the page, or 4px without margins, and from 10px above the window, for a pointer that overshoots. It stays while the pointer is in its 40px or beyond the window's top edge, and while a button is held, so dragging the window by it doesn't lose it. It waits for nothing: 50ms was tried, and was too little to tell a passing pointer by. A held button doesn't bring it out, so a dragged tab or a selection never moves the page.
- **Motion.** 0.15s on the sidebar's curve, at once with Reduced Motion. One value, how far down the bar reaches, lowers the cards, unveils the buttons, brings back the window's tint where the page had covered it, and moves the toasts down. The buttons are in place from the start, as Snap Layouts' window is placed from Maximise's bounds and nothing reports them again after a transform.
- **Hidden, it is not laid out.** A clipped drag region still moves the window (`index.css`), so a bar left there would take presses from the page's top.
- **It has no fill.** The cards that reach the window's top are lowered to its bottom (`--page-lowered`, `card.css`), with their own shadows, edges and corners, and an address bar atop the page goes down with them. Each page's `<wren-view>` reaches down past its card by as much, so it goes down at the size it has, as in the preview of a split. In whole points, or rounding would lay the page out again.

## Stages

1. **`chore:` Share what both need.** Move the hover code, add `useEdgeHover` and `useTopBar` (`"none"` and `"fixed"`), and take the left buttons out of the caption bar. Nothing looks different.
2. **`feat:` Auto-hide the top bar.** The switch, its description, the sidebar's top row, the page's inset, the bar, and `menu.showMainMenu`'s answer. The preview in Appearance drops its title bar as the setting is on.

## Verification

- **Mac:** `bun run check`, `bun run test:ts`, `bun run test:cargo`, `bun run format`. Unit tests for the bar's regions and for `EdgeHover`.
- **Windows laptop:** `bun run check` and `bun run test:cargo`.
- **For the user to try, on Windows:**
  - Point at the top edge, maximised and not, at 100% and 150% scaling, with Window Margins on and off. The page must not move.
  - Watch a real page as the bar comes out: it must move with its card, smoothly and without laying itself out again, and its corners stay clean. A `<wren-view>`'s own rendering has not been seen in this.
  - Resize from the top edge, drag the window by the bar, right-click it, and double-click it.
  - **Snap Layouts, the main risk.** Its flyout is another program's window. As the pointer goes over to it, the bar may think it was left, hide, and take the flyout with it. If so, the bar has to stay out while the flyout is up, which is a change in `platform/windows/window/`.
  - Open the Wren menu from the floating sidebar, and the Library from both.
  - Use Address Bar above the page, which goes down with the card and stays usable.
