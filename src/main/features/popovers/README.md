# `features/popovers/`

Chromium `App::popover` UI that Wren draws itself. See [src/main/README.md](../../README.md) for feature rules.

## Owns

- Routing each `PopoverRequest` to Wren UI or leaving it to Chromium (`mod.rs::answer`).
- Handling individual popover types: toasts (`toasts.rs`), find bar (`find_bar.rs`) and permission prompts (`permission_prompt.rs`).

## Does not own

- Popovers owned by another feature, such as the downloads bubble in `features/downloads/`.
- Wren UI that does not come through `App::popover`, such as `omnibox.rs`, `quit_warning.rs` and `page_info.rs`.
- Serialising popover payloads to pages, in `ipc/`.

## Invariants

- **Defer page notifications until after `App::popover` returns.** `mod.rs::once_open` schedules work with `MainThread::later` because the popover request is not open until Chromium's callback returns, and reading or mutating it synchronously fails (enforced by Wren Runtime error + review).
