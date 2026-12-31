# `features/windows/`

Chromium-hosting windows (`BrowserWindow`, Mini Wren, undocked DevTools), window list, spaces/Browsers, sessions and Layout Mode. See [src/main/README.md](../../README.md) for feature rules.

## Owns

- `Windows` state on `State` (`list.rs`), holding browser windows, undocked DevTools (`devtools.rs`, dropped first), Mini Wren windows (`mini_wren/`), session-restore state and held tabs (`held_tabs.rs`).
- `BrowserWindow` (`window/mod.rs`) and its per-window opaque state fields from other features (`Told`, `WindowOmnibox`, `WindowInputLocks`, `TopColours`, `WindowMedia`, `PageCounts`), edge hover (`window/hover.rs`) and layout placement (`window/place.rs`, `layout.rs`).
- Opening, closing and restoring windows (`open.rs`, `close.rs`, `session.rs`), adopting Chromium-opened Browsers (`browsers.rs`), switching spaces (`switch.rs`), moving tabs across spaces (`move_tabs.rs`) and Chromium window requests (`request.rs`).
- Telling each window's page what Chromium changed (`changes.rs`), what a context menu needs from its window (`menus.rs`), opening what the system asks the app to open (`open_urls.rs`), and showing Wren's and Chromium's own pages in a tab (`show_page.rs`).

## Does not own

- Pure `wren://` windows without a Chromium `Browser` (`Settings` in `features/settings/window.rs`, `Onboarding` in `features/onboarding.rs`, `Visualiser` in `features/visualiser.rs`).
- Space metadata CRUD, in `features/spaces.rs`.
- Native window framing and backdrops, in `platform/window.rs`.

## Invariants

- **Single window-removal path.** Every browser window leaves `state.windows` through `close.rs::remove`, which fails pending browser waiters and runs all per-window cleanup (download shelf, tab switcher, pending quit warnings, sidebar drags and front-menu refresh) only after its Browsers have closed (`beforeunload` can cancel a close). Gone-profile windows close via `close.rs::close_gone_profile` so profile deletion never quits the app, and closing a space's Browsers routes through `close.rs::close_place` (enforced by `pub(super)` on `Windows::remove`, `scripts/check/boundaries.ts` for `Browser::close_all`, and unit tests).
- **Every `open_browser` waiter is answered.** Concurrent callers queue on `Slot::Opening`, waiters are drained before `BrowserWindow::add` (outside `places`'s `RefCell` borrow), and every error, discard, `forget` or removal path fails queued waiters cleanly (enforced by `window/mod.rs` and `browsers.rs`).
- **Only persisted windows touch session rows.** `BrowserWindow::is_kept()` excludes Mini Wrens and off-the-record windows from SQLite session saves and `Tag` writes (enforced by `session.rs` and `window/mod.rs`).
- **Every Chromium `Browser` is adopted or closed.** `browsers.rs::place_opened` and `mini_wren/mod.rs::show` either attach each new `Browser` to a window or close it immediately so no invisible `Browser` leaks (enforced by review).
- **At most one `Browser` is in front per window.** `BrowserWindow::switch_to` updates the active space and `Browser` together so two Browsers never show on top of each other (enforced by review).
- **DevTools windows drop before browser windows.** `devtools` is declared before `windows` inside `Windows` (`list.rs`) so undocked DevTools windows tear down cleanly on exit (enforced by field order in `list.rs`).
- **Keep files under 1,000 lines.** Split by responsibility before any file in `windows/` approaches 1,000 lines or absorbs another feature's rules.
