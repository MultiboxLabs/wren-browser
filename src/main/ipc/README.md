# `ipc/`

Transport layer between the Rust main process and Wren's `wren://` pages. See [src/main/README.md](../README.md) for layer rules.

## Owns

- One contract file per JS namespace (`<namespace>.rs`) declaring calls and events in `contract!`, thin handlers and message senders.
- `contract.rs`: the `contract!` macro, `WebViewCall`/`WebViewEvent` and `RelayedCall`/`RelayedEvent` transport traits, sole registration/send entry points (`on`, `on_later`, `on_later_try` with first-reply-wins error handling) and codegen export test (`the_contract_is_whole`).
- `page.rs`: `WindowRef`, `PageRef` and `PageWindowRef` helpers.
- `told.rs`: per-window delivery cache (`Told`, held on `BrowserWindow`) and encapsulation helpers (`forget_changed`, `has_new_tab`).

## Does not own

- Application behaviour, feature rules or deciding when to notify pages. Those live in `features/`.
- Generated client code (`src/renderer/ipc/client.ts` for WebView pages and `src/renderer/ipc/relay.ts` for relayed `wren://` tab pages), written by `bun run codegen:ipc`.

## Invariants

- **Single source of truth for contracts and transports.** Every call and event is declared once in `contract!` and sent/registered solely through `contract.rs`. Contracts are WebView-only by default; relayed tab-page contracts must opt in explicitly via `transport: relay(...)` or `transport: webview + relay(...)`, enforced at compile time by `WebViewCall`/`RelayedCall` traits (enforced by Rust type system, `scripts/check/boundaries.ts` and `bun run codegen:ipc --check`).
- **`Told` internals stay inside `ipc/`.** Other modules interact with `BrowserWindow.told` only via `ipc::` functions such as `ipc::forget_changed` and `ipc::has_new_tab` (enforced by Rust visibility).

## Rules

- Keep handlers thin: unpack arguments, locate the window or `Browser`, call one feature action (or one direct Wren Runtime call when that single call is the entire action), and return the answer.
- Never record analytics inside a handler. The sole exception is `ipc/analytics.rs`, which forwards page-only UI events.
- Keep `ipc/`'s own non-contract files limited to `mod.rs`, `contract.rs`, `page.rs` and `told.rs` (`scripts/check/boundaries.ts`).
