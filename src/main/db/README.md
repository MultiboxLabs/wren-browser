# `db/`

Persistence layer for state Wren stores on disk. See [src/main/README.md](../README.md) for layer rules.

## Owns

- Wren's SQLite database (`wren.sqlite`) and schema migrations (`migrations.rs`), with one file per domain (spaces, pins, windows, settings, shortcuts, rows, profiles, onboarding, mini_wren, imports, analytics, theme).
- Standalone on-disk stores kept beside SQLite, such as `sidebar.rs` (`SidebarStore`) and `analytics.rs` (`UsageStore`).

## Does not own

- Chromium profile data (history, cookies, extensions). Read that from Wren Runtime in the relevant feature.
- Application side effects when data changes (broadcasts, analytics, menu refreshes). Those belong in `features/`.

## Invariants

- **Migrations are append-only.** `migrations.rs::MIGRATIONS` tracks `PRAGMA user_version`; never edit a shipped migration because existing databases have already run it (enforced by review).
- **Main-thread only.** `Db` lives on `State` and is never shared across threads (enforced by `!Send` / `rusqlite::Connection`).
- **Known caveat on open failure.** `Db::open` (`mod.rs`) logs an error and falls back to an in-memory SQLite database if `wren.sqlite` fails to open or migrate, meaning changes in that session are not saved. Revisit as a product decision if startup error UX is added.

## Rules

- `db/` calls no features and no other layers (`scripts/check/boundaries.ts`).
