# `features/extensions/`

Shipped extensions, profile extension eligibility and extension toolbar actions. See [src/main/README.md](../../README.md) for feature rules.

## Owns

- Bundling and configuring shipped extensions: uBlock Origin (`ad_block.rs`) and Wren Components (`components.rs`), plus deciding which profiles receive them (`mod.rs::for_profile`) and routing Wren Components' native host ports (`components.rs::Ports` -> `bridge.rs` for `wren://` tab pages, `tabs/auto_pip.rs` for watched videos).
- The `wren://` tab-page IPC relay (`bridge.rs`), accepting only `Page::relayed` origins from `pages/mod.rs` and falling back to an error reply if a response fails to send (such as exceeding 1 MiB).

## Does not own

- Extension source files and manifests, in the repository root `extensions/`.
- IPC calls for extension action buttons, in `ipc/extensions.rs`.

## Invariants

- **One file per shipped extension.** Only `ad_block.rs` knows uBlock Origin's ID/settings and only `components.rs` knows Wren Components' ID/relay config, so extension updates cannot leave stale IDs elsewhere (enforced by review).
- **No Wren Runtime calls inside `for_profile`.** `App::profile_extensions` runs synchronously while Chromium waits and forbids re-entrant Wren Runtime calls (enforced by Wren Runtime and review).
