# `popovers/`

A part. It is Chromium's popovers that Wren draws itself. [The main process](../../README.md) says what a part is and where code goes.

## What belongs here

- Which of Chromium's popovers Wren shows, and which it leaves to Chromium.
- What Wren does about each it shows, such as a toast, the find bar or a permission prompt, in a file of its own.

## What goes elsewhere

- A popover for something that has a part, in that part, as the downloads bubble is in `downloads/`.
- UI that Chromium doesn't ask for through `App::popover`, such as the omnibox, the quit warning and page info. Each is a part of its own.
- What a page is sent to draw one, in `ipc/`.

## Rules

- **Tell the page once Chromium's call is over,** with `once_open`. Until then the request isn't open, so there is nothing to read of it.
