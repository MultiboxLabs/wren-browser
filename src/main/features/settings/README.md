# `settings/`

A part. It is the user's settings and the Settings window they're changed in. [The main process](../../README.md) says what a part is and where code goes.

## What belongs here

- What follows a change to a setting, such as the updater following Automatic Updates and every profile following Password Manager.
- The Settings window, built on `platform::PageWindow`, as the onboarding window is.
- Whether Wren is the default browser, which the window shows beside the settings and every browser window's Library offers to change.
- The pages people can open from the Settings window, such as More Settings and About's links.

## What goes elsewhere

- Keeping the settings on disk, in `db/`.
- The window's page, in `src/renderer/pages/settings/`, and its calls, in `ipc/`.
- What a part does as it reads a setting, such as Mini Wren opening a link from another app, in that part.

## Rules

- **There is one Settings window at most.** Settings… and the Library's Settings button bring it forward once it's open, as a settings window does on the Mac.
- **Tell the pages of a change with `ipc::broadcast_settings`.** It reaches the Settings window as well as every browser window, so a setting a menu changes, such as Toggle Address Bar, shows there at once.
