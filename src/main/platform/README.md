# `platform/`

A layer. It is what differs by platform: what Wren asks the operating system for without Wren Runtime, and what one platform draws its own way in place of Wren Runtime's. [The main process](../README.md) says what a layer is and where code goes.

## What belongs here

- An interface for each thing Wren asks for, as a file here, and the platform's facts that differ, such as whether it has a menu bar.
- Each platform's implementation, under the same name in the platform's folder (`macos/` and `windows/`). Where a platform replaces Wren Runtime's version, as Windows does with context menus, the other platforms' implementations call Wren Runtime.

## What goes elsewhere

- Anything Wren Runtime does the same way on every platform. The code that calls it is a part's.
- What Wren does with what it asked for, and whatever needs `State`, such as which window owns a menu. That is behaviour, and the caller passes it in.

## Rules

- **Every item here exists on every platform, under one name, and each platform's folder implements it.** An interface file holds the documented item and passes it through to `current::<file>::<the same name>`, with no `cfg`; only `mod.rs` picks the folder. A type wraps its platform's type of the same name, and a fact sits in the file it is about. So every platform answers every call, and no caller asks which platform it is on.
- **A platform without a thing answers for itself,** in its own folder: None, `Unsupported` or nothing, as the interface's doc says. One that lacks a feature yet says so at the top of its file and in `WINDOWS_CHECKLIST.md`. A type it never builds meanwhile carries `#[cfg_attr(target_os = "…", expect(dead_code, reason = "…"))]`, which fails once it does, so the gap can't be forgotten.
- **An item is named for what it does,** not in a platform's terms, such as `secrets`, not `keychain`. One that only one platform does anything with takes that platform's prefix first (`macos_set_buttons`, `windows_show_system_menu`), so a caller sees that elsewhere it does nothing.
- **`objc2` and AppKit stay in `macos/`; `windows` and `windows_sys` stay in `windows/`,** so no other file compiles for one platform only.
- **It calls no part and no other layer,** so a part can call it without the two needing each other.

`bun run check` (`scripts/check-boundaries.ts`) checks the first rule's `cfg`s and the crates.
