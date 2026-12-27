# `extensions/`

A part. It is the extensions Wren ships, and the buttons of the user's own. [The main process](../../README.md) says what a part is and where code goes.

## What belongs here

- The ad blocker and Wren Components, and which profiles get them.
- What the buttons a page draws for the user's extensions do.
- Answering the pages that Wren Components relays to the app, and handing on what it says of other sites' pages.

## What goes elsewhere

- The extensions' own files, in the repository's `extensions/`.

## Rules

- **Each extension has one file, the only one that knows it.** A second place that knows an extension's ID or settings goes stale when the extension changes.
- **Deciding which profiles get them calls nothing of Wren Runtime's.** Chromium waits for that answer, and allows no call there.
