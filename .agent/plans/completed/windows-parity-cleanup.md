# Windows parity cleanup

A record of a completed plan. It cleaned up what the Windows chrome work left: warnings fail the check, context menus go through a `platform/` interface, the Windows menu popup is the main menu itself, `platform/` and the pins were split and tidied, failed page calls are logged, and the settings, menu and switch styles have a file for each platform. `git log -p -- .agent/plans/completed/windows-parity-cleanup.md` has the plan itself.

- **Commits.** `715e18cd`, `eb05cc20`, `efcc57f9`, `27f73a1e`, `94008a99`, `974b79dd`, `fc37b2e1`, `e1ae5030`, `e96399f8`, `0c1491b6`, `dd735abb`, `6a278449`, `0a9823f4`, `a278cbb7`, `4ad38931`, `145c87f3`, `e00c5519` (close-out).
- **Settled.**
  1. Context menus are a `platform/` interface. Windows draws its own, and every other platform calls Wren Runtime's. What needs `State` is passed in.
  2. The Windows popup walks `main_menu()`'s tree and lives in `menus/`. A command chosen there enters the core through `app::commands::menu_command`. Wren keeps its own labels for the Chromium commands the popup lists, and nothing was asked of Wren Runtime.
  3. Quit is "Exit" on Windows.
  4. The Windows menu engine stays in this repository. Moving it into Wren Runtime is a possible later step.
  5. Code that only Windows compiles is checked on a Windows machine before its commit.
- **Replaced since,** by the agent rules rewrite: that a rule is reworded and never excepted, and the one shape for `platform/` in which every item passes through under a platform's prefix.
- **Deferred.** Nothing was put off. The user's checks of the context menus and the menu popup in both apps, of Windows' window behaviour, and of the Settings window's width on each platform were never reported back.
