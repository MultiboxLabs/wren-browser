# `platform/`

A layer. It is what differs by platform: what Wren asks the operating system for without Wren Runtime, and what one platform draws its own way in place of Wren Runtime's. [The main process](../README.md) says what a layer is and where code goes.

## What belongs here

- An interface for each thing Wren asks for, as a file here.
- Each platform's implementation, under the same name in the platform's folder (`macos/` and `windows/`). Where a platform replaces Wren Runtime's version, as Windows does with context menus, the other platforms' implementations call Wren Runtime.

## What goes elsewhere

- Anything Wren Runtime does the same way on every platform. The code that calls it is a part's.
- What Wren does with what it asked for, and whatever needs `State`, such as which window owns a menu. That is behaviour, and the caller passes it in.

## Rules

- **The rest of the app calls only what this module exports,** so no part needs a `#[cfg]`. Future platforms add their folders beside `macos/` and `windows/`.
- **`objc2` and AppKit stay in `macos/`; `windows` and `windows_sys` stay in `windows/`,** so no other file compiles for one platform only.
- **An interface is named for what it does,** not in a platform's terms, such as `secrets`, not `keychain`, so its callers read the same on every platform.
- **A hook that code for every platform calls, but only one platform has, uses that platform's prefix** (such as `macos_app_preferences` or `set_windows_maximize_button`), under the same name here and in that platform's folder. Its fallback for other platforms (`None`, `ErrorKind::Unsupported` or doing nothing) is written once here.
- **An interface that only one platform's code calls is gated once,** at its `mod` and `pub use` in `platform/mod.rs`, with no fallback. A fallback nobody calls needs `allow(dead_code)`, and hides the gap.
- **An interface with no implementation in any platform's folder is in the wrong folder.** It is not platform code.
- **It calls no part and no other layer,** so a part can call it without the two needing each other.
