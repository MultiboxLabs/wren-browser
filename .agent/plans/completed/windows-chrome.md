# Windows chrome

## Progress and current state

- **Status.** completed
- **Completed commits.**
  - `d504b6a` `feat: add native win32 fluent context menu engine`
  - `8d2704c` `feat: add windows caption chrome, app menu, and native menu routing`
  - Round 3 & close-out commit: WinUI 3 Settings redesign, shared cross-platform Menu/Switch/Fluent tokens, resizable non-macOS Settings window, Windows shortcuts & preview polish, `WINDOWS_CHECKLIST.md` update, and archived plan
- **Settled decisions.**
  1. **Mica/Acrylic without DWM ghost buttons:** `WS_EX_NOREDIRECTIONBITMAP` + `DWMWA_SYSTEMBACKDROP_TYPE` without `DwmExtendFrameIntoClientArea(-1)` keeps real Windows 11 Mica/Mica Alt/Acrylic through Chromium's `transparent: true` views while eliminating ghost caption buttons.
  2. **Main browser window chrome:** Full-width `40px` caption strip on Windows (`!hasNativeWindowButtons()`) with Wren App Menu, sidebar toggle, drag region, and full-height WinUI 3 `WindowControls` + layered `HTMAXBUTTON` Snap Layouts overlay.
  3. **Native Win32 WinUI 3 context menus:** Custom Direct2D/DirectWrite + WIC + `ACCENT_ENABLE_ACRYLICBLURBEHIND` + `DWMWCP_ROUND` + `DWMWA_CLOAK` cascading popup menu engine routing both Wren's menus (including the top-left Wren App Menu) and Chromium's page/side-panel/web-view context menus.
  4. **WinUI 3 Settings & cross-platform controls:** Shared `components/ui/fluent.css` palette (`--fluent-*`), unified single-component `Menu` & `Switch` with macOS/Windows CSS variants (0px macOS regression verified), `48px` WinUI title bar with `8px` grid alignment, stacked `6px` cards on `--fluent-layer`, `WindowSize::FixedWidth` restricted to macOS only (`WindowSize::Resizable` + Maximize/Snap Layouts + `1000px` max pane width on Windows/other platforms).
  5. **Default-browser UX pre-installer:** Keep Onboarding (`makeBodyWindows`), Library card, and Settings wired as-is; `.html`/Default Apps registry verification stays with the Windows installer work.
- **Findings from Rounds 1 & 2 review.**
  - `WS_EX_NOREDIRECTIONBITMAP` + `DWMWA_SYSTEMBACKDROP_TYPE` without `DwmExtendFrameIntoClientArea(-1)` eliminated the DWM ghost caption buttons while preserving real Windows 11 Mica / Mica Alt / Acrylic.
  - Full-height (`height: 100%`) `WindowControls` paired with the `40px` caption bar (Main, Mini Wren, Onboarding) and `48px` Settings title bar align cleanly across all four windows.
  - `DWMSBT_TRANSIENTWINDOW` drops to its inactive solid grey fallback on `WS_EX_NOACTIVATE` popups; `SetWindowCompositionAttribute(ACCENT_ENABLE_ACRYLICBLURBEHIND)` + `DWMWCP_ROUND` + `DWMWA_CLOAK` synchronous first paint delivers genuine always-blurred frosted Light (`#FCFCFC`) and Dark (`#1F1F1F`) Acrylic with a smooth `150ms` height-unroll + fade/glide spawn animation.
  - `<wren-view>` embeds tabs and side panels via DirectComposition rather than positioned Win32 child `HWND`s, so capturing `GetCursorPos` synchronously on mouse/touch Chromium context-menu triggers and attaching popup ownership to the top-level `PageWindow`'s `web_view.view()` anchors menus accurately everywhere.
  - Adding `will-change: transform` on `[data-press]` under `:root[data-platform="windows"]` eliminated the 1px fractional-DPI tap snap on scaled buttons.
- **Findings from Round 3.**
  - Unlayered component CSS beats Tailwind utilities, so a Windows rule like `.settings-group > *` also restyles anything else that reuses the class (More Settings' button did): name the element (`div.settings-group`).
  - `Button shape="none"` leaves layout to `className`; without `grid place-items-center` its icon sits top-left.
  - Chromium draws no native clear button on an `appearance: none` search input, so the Windows search field has its own.
  - Stacked inset box-shadows double where they overlap and curl up rounded corners; Windows controls use real 1px borders with WinUI's per-side colours (`--fluent-border-*`) and a 2px accent bottom focus border.
  - Measured sidebar/title-bar alignment grid: `48px` title bar so Back sits `8px` from top/side/search; sidebar boxes `8px` from edges/dividers; icons centred on `--settings-icon-column`; `16px` card padding, `64px` one-line rows, `28px` pane insets, and `1000px` max pane content width on wide/maximised windows.
  - Windows `WindowPreview` has its own clipped geometry at macOS scale; macOS rendering is pixel-identical to HEAD across General, Appearance, and open menus in light and dark mode.
  - `WindowSize::FixedWidth` is macOS-only (`#[cfg_attr(not(target_os = "macos"), allow(dead_code))]`); non-macOS platforms use `WindowSize::Resizable` (`820×620`, min `640×400`) with Maximize/Restore and Snap Layouts enabled.
- **Next step.** Plan 3 (`windows-integrations`, Plan mode).

## Goal and non-goals

Today Wren Browser boots on Windows with a frameless Win32 `WS_OVERLAPPEDWINDOW` and top resize edge, but it has no Windows Window Control buttons, no menu bar replacement (`HAS_MAIN_MENU = false`), no Windows fullscreen (`F11`) or Quit action, unclickable DWM ghost caption buttons behind transparent top-right corners on Settings and Onboarding, a cold-launch Jump List race, and several macOS-tuned CSS/shortcut layouts.

After this plan, Wren Browser feels native and complete to operate on Windows: custom React Window Control buttons with Windows 11 Snap Layouts across all four window types, a clean backdrop/surface treatment without DWM ghost buttons, a Windows app menu covering every action in `main_menu.rs` alongside `F11` fullscreen, Quit, and a reliable Jump List, plus Windows-tuned shortcut controls, corners, typography, and DPI scaling.

Non-goals for this plan:

- Replacing the Plan 1 platform stubs (`apps`, `files`, `installed_apps`, `keyboard`, `secrets`, `shortcut`) and Windows browser import (Plan 3, `windows-integrations`).
- Windows auto-updater, E2E/perf runner ports, installer/registry default-browser registration, code signing, and release publishing (deferred).

## Read first

- `WINDOWS_CHECKLIST.md`: Plan 2 (`windows-chrome`) scope.
- `src/main/platform/windows/window/{mod.rs, caption.rs, frame.rs, full_screen.rs, state.rs}`: Win32 `PageWindow`, `WM_NCCALCSIZE`, DWM backdrop, top resize-edge overlay, full screen, and window state transitions.
- `.wren/runtime/samples/wren-web-sample/host/src/platform/windows/{caption.rs, window.rs}` and `ui/src/window/CaptionButtons.tsx`: reference layered `HTMAXBUTTON` overlay, hover tracking, and Segoe Fluent Icons caption buttons.
- `src/main/platform/window.rs`, `src/main/ipc/window.rs`, and `src/renderer/ipc/window.ts`: cross-platform `PageWindow` wrapper, `PageRef`, and window IPC pair.
- `src/renderer/pages/ui/{app.tsx, mini-wren.tsx}`, `src/renderer/components/address/page-bar.tsx`, `src/renderer/components/side-panel.tsx`, `src/renderer/components/sidebar/sidebar.tsx`: main browser window and Mini Wren layouts.
- `src/renderer/components/settings/frame.tsx`, `src/renderer/components/settings/settings.css`, `src/renderer/pages/settings/{settings.tsx, links.ts, panes/updates.tsx, panes/window-preview.tsx}`: Settings chrome, `PaneToolbar`, Updates, Acknowledgements, and WindowPreview.
- `src/renderer/pages/onboarding/{onboarding.tsx, onboarding.css, steps/default-browser.tsx}`: Onboarding frame and clean slate backdrop.
- `src/main/menus/{main_menu.rs, mod.rs, icon.rs}`, `src/main/app/{callbacks.rs, commands.rs, mod.rs}`, `src/main/shortcuts/{commands.rs, list.rs}`: logical main menu, Jump List, command dispatch, and shortcut registration.
- `src/renderer/components/settings/shortcut-field.tsx`, `src/renderer/utils/shortcut.ts`, `src/renderer/index.css`, `src/renderer/components/space-background.tsx`, `src/renderer/components/library/library.tsx`: shortcut recording/layout, `--window-corner`, space backgrounds, and Library traffic-light clearance.

## Open questions and design decisions

1. **Windows backdrop vs solid theme-aware window surface.**
   - _Option A (Recommended):_ Drop `DwmExtendFrameIntoClientArea(-1)` and `DWMWA_SYSTEMBACKDROP_TYPE` on Windows (matching `wren-web-sample`) and use clean solid theme-aware window surfaces (`#f3f3f3` / `#202020` in Win32 + opaque/material-backed surfaces in Settings, Onboarding, Mini Wren, and `SpaceBackground` on Windows). Immediately eliminates DWM ghost caption buttons on every window, gives consistent contrast across Windows 10 & 11, and avoids Chromium DirectComposition / extended-frame quirks.
   - _Option B:_ Keep Windows 11 `DWMWA_SYSTEMBACKDROP_TYPE` (Mica / Mica Alt / Acrylic) and probe suppressing ghost caption buttons (for example, computing `WM_NCCALCSIZE` insets manually instead of delegating to `DefWindowProcW`, or covering the caption band) in Round 1 to see if Mica/Acrylic actually looks noticeably better through `transparent: true` `WebView`s.
   - _Recommendation:_ Option A first (clean, predictable, matches `wren-web-sample`). If you want to see whether Windows 11 Mica/Acrylic can work without ghost buttons, we can test Option B as a quick Round 1 probe before settling.

2. **Main browser window: where Window Control buttons (and the App Menu trigger) live.**
   - Unlike Mini Wren (`Toolbar`), Settings (`header`), and Onboarding (open top-right drag band), the main browser window has **no top bar over `<main>` when `Address Bar = Sidebar`** (the default): the `<wren-view>` reaches within `10px` (or `0px` with Window Margins off) of the top-right corner, and the sidebar can also be collapsed. When `Address Bar = Above Page`, `PageAddressBar` lives _inside_ each tab card (and splits have two cards side by side, or a `SidePanel` can sit on the right, or a space can have no active tab).
   - _Option A (Recommended):_ On Windows (`!hasNativeWindowButtons()`), add a **slim full-width top caption strip (`32px`, standard Windows 11 caption height)** at the top of the main browser window (hidden in fullscreen) drawn over `SpaceBackground`:
     - Left: Wren App Menu trigger button (`≡` / Wren menu) and Sidebar toggle button (and keep `Navigation` in the sidebar top row or beside it as we tune).
     - Middle: uninterrupted `.drag` title bar (always draggable + double-click to maximize, even when the sidebar is collapsed and Window Margins are off).
     - Right: flush top-right Windows Window Control buttons (`Minimize`, `Maximize/Restore` with `HTMAXBUTTON`, `Close`, `46×32px` each).
     - Consistent across `Address Bar = Sidebar` vs `Above Page`, sidebar open vs collapsed, Window Margins on vs off, split tabs, open `SidePanel`, and empty spaces, with zero overlap over web content.
   - _Option B:_ No full-width bar when `Address Bar = Above Page` — somehow merge controls into the right-most card header and only add a strip when `Address Bar = Sidebar` (fragile with splits, `SidePanel`, empty spaces, and moving `HTMAXBUTTON` rects).
   - _Recommendation:_ Option A. We can tune its height, button alignment, and whether sidebar header controls stay in the sidebar or move up during Round 1 / Round 2 visual reviews.

3. **Windows App Menu implementation (`HAS_MAIN_MENU = false`).**
   - _Option A (Recommended):_ Trigger a **native Windows menu via Wren Runtime's `show_context_menu`** (`mt.create_context_menu(view, point)` + `menu.show(items, ...)`) anchored under the top-left Wren menu button. Wren Runtime renders native Windows 11 menus with submenus, checkmarks, disabled states, and automatic shortcut labels from `Wren_SetShortcuts`, never clips to the window or collides with `<wren-view>`, and evaluates enabled/checked state straight from Rust (`front_menu(state)` + `browser.is_chromium_command_enabled(cmd)`).
   - _Option B:_ Extend our React Radix `Menu` (`src/renderer/components/ui/menu.tsx`) with nested submenus and shortcut hints, fetching a serialized menu tree over IPC. Matches Wren's `.surface` popover styling and works in Vite browser preview, at the cost of extra IPC plumbing and submenu styling.
   - _Recommendation:_ Option A for reliability and zero state drift with `main_menu.rs`, or Option B if you strongly prefer Wren's React `.surface` styling over Win32 native menus.

4. **Windows Quit shortcut and Updates / Default Browser UX while deferred.**
   - **Quit:** Add a `QUIT` app command (`mt.quit()`) in the Windows App Menu. Recommendation: no extra global shortcut (matching standard Windows browsers where `Alt+F4` closes windows and Exit is in the menu; or bind `Ctrl+Shift+Q` if preferred).
   - **Updates controls in Settings** (`src/renderer/pages/settings/panes/updates.tsx`): while `status === null` (Windows updater deferred), disable `Update Channel` and `Automatic Updates` alongside the already-disabled `"Updates are unavailable."` row (rather than hiding the whole section, so Settings layout stays predictable and matches Dev builds).
   - **Default Browser UX before the Windows installer exists:** Keep the existing `defaultBrowser` UI enabled so it stays wired to Wren Runtime, or hide/suppress the Onboarding step / Library nudge card on Windows until the installer registers `ProgID` / `http` / `https` / `.html`? Recommendation: check what `mt.default_browser()` and `mt.set_default_browser()` do on Windows in Round 2 (and test `.html` launch routing to `openURLs`) before deciding whether to soften the prompt pre-installer.

## Planned rounds

Work stays uncommitted while visually tuning each round; commit cleanly once a round settles.

### Round 1: Backdrop, Window-State IPC, Window Control buttons & Snap Layouts

- **Slice.**
  1. **Backdrop & ghost caption buttons (`src/main/platform/windows/window/mod.rs` + CSS):** Apply the chosen Decision 1 approach so DWM ghost caption buttons disappear on Settings and Onboarding and every window has a clean light/dark surface.
  2. **Platform & IPC plumbing (`src/main/platform/window.rs`, `src/main/platform/windows/window/{mod.rs, caption.rs, state.rs}`, `src/main/platform/macos/window/mod.rs`, `src/main/ipc/window.rs`, `src/renderer/ipc/window.ts`):**
     - Move `window.close` onto `handle_page` (`PageRef::close`) so Settings and Onboarding can close via IPC (preserving each window's `should_close` / `mt.quit()` / `state.settings_window.take()` lifecycle).
     - Add `is_maximized` / `watch_maximized` on `PageWindow` (returning `false` / no-op on macOS), plus `window.minimize`, `window.maximize` (toggle maximize/restore), and `window.maximized` / `onMaximized` IPC.
     - Add `window.setMaximizeButton` (`windows_set_maximize_button_rect`) + `window.maximizeHovered` / `onMaximizeHovered` IPC, backed by the `MAXIMISE` transparent layered `HTMAXBUTTON` overlay `HWND` in `caption.rs` (mirroring `wren-web-sample`, positioned under `TOP_EDGE` so resizing from the button's top edge still works, and hidden when fullscreen or non-maximizable).
     - Optional: add `window.showSystemMenu` (`GetSystemMenu` + `TrackPopupMenu`) for right-click on title bar / `Alt+Space`.
  3. **React Window Control buttons (`src/renderer/components/window-controls.tsx`):**
     - Maximizable (Minimize, Maximize/Restore, Close) and non-maximizable (Minimize, Close — or Minimize, disabled Maximize, Close) variants using Segoe Fluent Icons / crisp vector glyphs, Windows 11 hover/active/inactive states (`#c42b1c` close hover), reporting the maximize button's rect on layout, resize, and `devicePixelRatio` changes.
     - Wire into all four windows:
       - Main browser window (per Decision 2)
       - Mini Wren (`PageWithToolbar`, coordinating with `OpenButton`; omitted on `NewTabOmnibox`)
       - Settings (`SettingsFrame`, non-maximizable, coordinating with `PaneToolbar` and trimming unused macOS top-left traffic-light clearance)
       - Onboarding (`Onboarding`, non-maximizable, top-right drag band)
  4. Update `document.documentElement` with `data-maximized` (alongside `data-full-screen`) and set `--window-corner` for Windows 11 (`8px` restored, `0px` when `[data-maximized]` or `[data-full-screen]`).
- **Findings.** _(filled in after Round 1 review in `Wren\Wren.exe`)_

### Round 2: Windows App Menu, Fullscreen/Quit commands, Jump List & Updates/Default Browser

- **Slice.**
  1. Add `TOGGLE_FULL_SCREEN` (`F11` on Windows) and `QUIT` commands across `src/main/menus/main_menu.rs`, `src/main/shortcuts/commands.rs`, and `src/main/app/commands.rs` (plus `src/renderer/state/shortcuts.ts` / `src/strings/en/` where needed so `bun run test:cargo` shortcut parity test passes).
  2. Implement the Windows App Menu (per Decision 3) with an explicit disposition table for every item in `main_menu.rs` (App, File, Edit, View, Spaces, History, Tab, Window, Debug-only Development), preserving `front_menu(state)` blocked-window / profile-window / Mini Wren / peek / onboarding enabled rules and live Chromium command enabled states.
  3. Fix the cold-launch taskbar Jump List race in `src/main/app/{callbacks.rs, mod.rs}`: buffer early `menu_command` calls received before `ui_profile` finishes initializing (and before startup completes) and replay them once `State::start` finishes (skipping if onboarding is open).
  4. Handle Updates controls in `src/renderer/pages/settings/panes/updates.tsx` when `status === null` and verify default-browser + `.html` launch behaviour on Windows.
- **Findings.** _(filled in after Round 2 review in `Wren\Wren.exe`)_

### Round 3: Shortcuts UI, Visual Polish, Copy & DPI Audit

- **Slice.**
  1. Widen `ShortcutField` (`src/renderer/components/settings/shortcut-field.tsx`, replacing hardcoded `w-18` with a width/padding that fits `Ctrl+Shift+I` and `Alt+Shift+Down` without clipping while keeping columns aligned).
  2. Fix `keyOfCode` in `src/renderer/utils/shortcut.ts` so Windows shortcut recording uses US-layout physical key codes (matching `WrenKeyboard.h`) instead of `navigator.keyboard.getLayoutMap()` on non-US Windows layouts, with unit tests.
  3. Adapt `WindowPreview` (`src/renderer/pages/settings/panes/window-preview.tsx`) on Windows (Windows-style top-right controls instead of macOS traffic-light circles) and audit macOS top-left clearance in `src/renderer/components/library/library.tsx` (`h-11` spacer) and `src/renderer/components/settings/frame.tsx`.
  4. Audit `:root:not([data-glass])` CSS fallbacks, Windows typography (`Segoe UI` sizing/weights/smoothing), scrollbars, `.drag` / `.no-drag` regions (including caption double-click to maximize), DPI scaling (`100%`, `125%`, `150%`, `200%`, mixed-DPI multi-monitor), and macOS-only copy/acknowledgements (`src/renderer/pages/settings/links.ts`, `src/strings/en/settings.json`).
  5. Cleanup pass, update `WINDOWS_CHECKLIST.md` and `.agent/traps.md` if needed, and archive this plan on completion.
- **Findings.** _(filled in after Round 3 review in `Wren\Wren.exe`)_

## Verification

Automated checks before every commit:

- `bun run format`
- `bun run check`
- `bun run test:ts`
- `bun run test:cargo`
- `bun run build` on Windows (`x86_64-pc-windows-msvc`)

User checks in `Wren\Wren.exe` across rounds:

1. **Round 1:** Launch `Wren\Wren.exe` and inspect main window, Mini Wren, Settings, and Onboarding in light and dark mode, active and inactive: confirm no DWM ghost caption buttons appear, backdrop/surface looks clean, Window Control buttons minimize/maximize/restore/close properly on all four windows, hovering the maximize button triggers Windows 11 Snap Layouts and highlights the button, top-edge resize still works above the maximize button, and double-clicking the drag bar maximizes/restores.
2. **Round 2:** Test the Windows App Menu (checking enabled/disabled states across normal window, profile/incognito window, blocked dialog, Mini Wren, and peek), `F11` fullscreen toggle and exit, Quit, Settings > General Updates/Default Browser controls, and taskbar Jump List (`New Window` / `New Incognito Window`) while running and from a cold start.
3. **Round 3:** Open Settings > Shortcuts (verify `Ctrl+Shift+I` / `Alt+Shift+Down` do not clip and shortcut recording matches), Settings > Appearance (`WindowPreview`), Library panel, and test across DPI scales (`100%`, `125%`, `150%`, `200%` / mixed-DPI if available).
