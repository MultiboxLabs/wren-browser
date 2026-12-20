# Windows chrome

A record of a completed plan. Wren on Windows got its caption bar with window buttons and Snap Layouts, a menu in place of the menu bar, context menus drawn in Windows 11's style, and Settings, menus, switches and shortcuts styled for Windows. `git log -p -- .agent/plans/completed/windows-chrome.md` has the plan itself.

- **Commits.** `63b804fb`, `bf5ae061`, `ff93b476`, `5640bab2` (close-out). The plan named the first two by hashes that no longer exist.
- **Settled.**
  1. The window's backdrop is Mica or Acrylic from `DWMWA_SYSTEMBACKDROP_TYPE` with `WS_EX_NOREDIRECTIONBITMAP`. The frame is not extended into the client area, which is what drew ghost caption buttons.
  2. The browser window has a 40px caption strip across its top, with the menu button, the sidebar's button, a drag region and the window buttons. The maximise button has a layered overlay, so Snap Layouts shows.
  3. Windows' context menus are Wren's own, drawn with Direct2D on an acrylic popup, for Wren's menus and Chromium's alike.
  4. Settings follows WinUI 3 on a shared palette (`components/ui/fluent.css`), and its window resizes freely on Windows.
  5. Making Wren the default browser is wired as on macOS. Checking the registry's side waits for the installer.
- **Redone since.** The parity cleanup moved the menus' routing into `platform/`, and made the menu button's popup the main menu itself in place of a second copy of it.
- **Deferred.** Windows' own integrations and browser import, the updater, an installer, signing and publishing.
