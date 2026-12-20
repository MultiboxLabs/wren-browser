# `platform/`

A layer. It is what differs by platform: what Wren asks the operating system for without Wren Runtime, and what one platform draws its own way in place of Wren Runtime's. [The main process](../README.md) says what a layer is and where code goes.

## What belongs here

- An interface for each thing Wren asks for, as a file here, and the platform's facts that differ, such as whether it has a menu bar.
- Each platform's implementation, under the same name in the platform's folder (`macos/` and `windows/`). Where a platform replaces Wren Runtime's version, as Windows does with context menus, the other platforms' implementations call Wren Runtime.

## What goes elsewhere

- Anything Wren Runtime does the same way on every platform. The code that calls it is a part's.
- What Wren does with what it asked for, and whatever needs `State`, such as which window owns a menu. That is behaviour, and the caller passes it in.

## Rules

- **A thing more than one platform has gets one name,** for what it does and not in one platform's terms, such as `secrets`, not `keychain`. Then another platform can answer it too.
- **A hook only one platform has carries that platform's prefix,** as `macos_set_buttons` and `windows_show_system_menu` do. On the others it does nothing, or answers no. The prefix tells a reader that the call is ignored elsewhere. Once a second platform has the thing, it gets one name.
- **A platform without a thing gives one honest answer:** None, `Unsupported`, or a `HAS_` constant the caller reads first. It never reports a state it cannot see. One that lacks a feature yet says so at the top of its file. A type it never builds meanwhile carries `#[cfg_attr(target_os = "…", expect(dead_code, reason = "…"))]`, which fails once it does, so the gap can't be forgotten.
- **An interface file has no `cfg`.** It holds the documented item and passes it through to `current::<file>::<the same name>`, and only `mod.rs` picks the folder. So every machine compiles every interface, and no caller asks which platform it is on.
- **A platform's crates stay in its folder:** `objc2` and AppKit in `macos/`, `windows` in `windows/`, and whatever else `Cargo.toml` gives one platform alone. So no other file compiles for one platform only.
- **It calls no part and no other layer,** so a part can call it without the two needing each other.

`bun run check` (`scripts/check-boundaries.ts`) checks the interface files' `cfg`s and the crates.
