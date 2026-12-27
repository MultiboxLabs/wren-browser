# `ipc/`

A layer. It is how the main process talks to Wren's own pages. [The main process](../README.md) says what a layer is and where code goes.

## What belongs here

- Handling the calls a page makes.
- The functions app code calls to send a page a message.
- What each page has been told, so the same is not sent twice.

## What goes elsewhere

- What a call does, and when a page is sent a message. That is behaviour, and it goes in the part it is about, Chromium's own UI included.

## Rules

- **It carries, and decides nothing.** A handler reads the call, calls one action of a part, and answers. A function that sends turns what it is given into what the page reads. Anything more is code a menu, a key or Chromium can't reach.
- **Each file pairs with one in `src/renderer/ipc/`.** They are one call, so change both in the same commit. A file is named as its pair is, in snake case, which is not always its part's name. `bun run check` fails on a file with no pair.
- **Never count in a handler.** The action counts, so a menu that asks for the same thing is counted too.
