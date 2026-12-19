# `platform/`

A layer. It is what Wren asks the operating system for without Wren Runtime. [The main process](../README.md) says what a layer is and where code goes.

## What belongs here

- An interface for each thing Wren asks for, as a file here.
- Each platform's implementation, under the same name in the platform's folder (`macos/` and `windows/`).

## What goes elsewhere

- Anything Wren Runtime does. It is the same on every platform, so the code that calls it is a part's.
- What Wren does with what it asked for. That is behaviour, and it goes in a part.

## Rules

- **The rest of the app calls only what this module exports.** Future platforms add their folders beside `macos/` and `windows/`.
- **`objc2` and AppKit stay in `macos/`; `windows` and `windows_sys` stay in `windows/`.**
- **An interface is named for what it does,** not in a platform's terms, such as `secrets`, not `keychain`.
- **Single-platform hooks use a platform prefix** (such as `macos_app_preferences`, `macos_open_full_disk_access`, `macos_read_property_list`, `set_macos_buttons`, and future `windows_*`), under the same name in both `platform/` and that platform's folder. `platform/` handles the non-matching-OS fallback (`None`, `ErrorKind::Unsupported`, or a no-op) once so callers stay `#[cfg]`-free and other platforms need no stubs.
- **An interface with no implementation in any platform's folder is in the wrong folder.** It is not platform code.
- **It calls no part and no other layer.**
