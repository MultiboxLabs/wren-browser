# `pages/`

Scheme layer that serves `wren://` assets, icons, artwork and tab previews. See [src/main/README.md](../README.md) for layer rules.

## Owns

- `Page` definitions for every `wren://` entry point (`UI`, `ONBOARDING`, `SETTINGS`, `GAME`, `MIGRATE`, `DESIGN`) and serving them from embedded/bundled files or the Vite dev server (`dev_server.rs`).
- Content-Security-Policy headers (`policy.rs`) restricting scripts to Wren's own assets.
- In-memory image registries served by ID: favicons/thumbnails (`icons.rs`) and tab previews/media artwork (`tab_images.rs`).

## Does not own

- The React pages themselves, in `src/renderer/pages/`.
- Page IPC calls and events, in `ipc/`.

## Invariants

- **Every renderer page has a `Page` entry here.** The build checks page definitions against built assets, and `Page::relayed` is the single Rust source of truth for tab-relayed `wren://` pages (checked against `manifest.json` and `bridge/worker.js` by `scripts/wren-components/bridge-pages.test.ts` and against `contract!` by `ipc/contract.rs`).
- **Strict CSP on built pages.** Built `wren://` pages execute only their own bundled scripts (`policy.rs`, enforced by unit tests).

## Rules

- `pages/` calls no features and no other layers (`scripts/check/boundaries.ts`).
