# Windows foundation

A record of a completed plan. Wren compiles, passes its checks and unit tests, builds `Wren\Wren.exe` and opens a working window on Windows x64, and CI runs the checks there. `git log -p -- .agent/plans/completed/windows-foundation.md` has the plan itself.

- **Commits.** `82fd4e53` (the plan), `517f564b`, `1c3f8cce`, `166b24a6`, `63a8529d` (close-out). The checks, the unit tests and a build ran on Windows, and the user started `Wren\Wren.exe` and confirmed it works.
- **Settled.**
  1. A page window is a real `WS_OVERLAPPEDWINDOW` with a title bar drawn in its client area (`WM_NCCALCSIZE`), not a `WS_POPUP`, so Windows keeps drawing its shadow, rounded corners and animations, and Snap works.
  2. Mini Wren is an ordinary top-level window, so it is on the taskbar and in Alt-Tab.
  3. CI's `check` and `test` jobs run on macOS and Windows.
- **Deferred.** The window buttons, a menu in place of the menu bar, full screen's key and Windows' styling went to the Windows chrome plan. Still to do: Windows' own `apps`, `files`, `installed_apps`, `keyboard`, `secrets` and `shortcut`, importing from browsers on Windows, the updater, the E2E and performance runs, an installer, signing and publishing.
