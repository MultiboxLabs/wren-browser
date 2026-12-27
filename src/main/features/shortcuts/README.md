# `shortcuts/`

A part. It is the keys Wren runs, and the user's choice of them in Settings' Shortcuts pane. [The main process](../../README.md) says what a part is and where code goes.

## What belongs here

- The commands the pane lists, each with its default key and who gets that key when a site uses it too.
- What the user changed of them, as it is now, what has a key, and whether it may be a command's.
- Wren Runtime's shortcut list, which the main menu sets with each menu, and which of its keys go on to the page.

## What goes elsewhere

- Keeping the user's changes on disk, in `db/`.
- The main menu's items, which show the keys, in `menus/`, and what each command does, in `app/` and the part it is about.
- The pane, in `src/renderer/pages/settings/`, and its calls, in `ipc/`.

## Rules

- **No two commands have one key, and no command has a key Wren keeps.** Wren Runtime refuses the whole list for one key on two actions at one moment, and every key then stops working.
- **A command's ID is kept on disk.** Renaming one forgets the key the user gave it, so give a new command a new ID instead.
