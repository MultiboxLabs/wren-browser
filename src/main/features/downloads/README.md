# `features/downloads/`

Download lists, thumbnails, actions and shelf coordination. See [src/main/README.md](../../README.md) for feature rules.

## Owns

- Reading and formatting active/recent downloads for the shelf and full history for the Library (`mod.rs`, `item.rs`).
- Asynchronous file thumbnails and file-type icons (`thumbnails.rs`).
- Executing download context-menu actions and native file dragging (`mod.rs`).
- Handling Chromium's downloads bubble (`shelf.rs`, routed from `features/popovers/`).

## Does not own

- Building the download context menu, in `menus/download.rs`.
- IPC serialization and delivery diffing, in `ipc/downloads.rs` and `ipc/told.rs`.
- Actual file downloading, which Chromium performs.
