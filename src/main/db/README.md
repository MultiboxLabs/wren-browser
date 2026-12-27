# `db/`

Pure persistence layer for state Wren stores on disk. See [src/main/README.md](../README.md) for layer rules.

## Owns

- Wren's SQLite database (`wren.sqlite`) and schema migrations (`migrations.rs`), with one file per domain (`spaces`, `pins/`, `windows`, `settings`, `shortcuts`, `rows`, `profiles`, `onboarding`, `mini_wren`, `imports`, `analytics`, `theme`).
- Standalone on-disk stores kept beside SQLite, such as `sidebar.rs` (`SidebarStore`) and `analytics.rs` (`UsageStore`).

## Does not own

- Chromium profile data (history, cookies, extensions) or Wren Runtime types.
- Browser policy, such as profile syncing, avatar colours, default spaces or applying onboarding's first-space choice (`features/profiles/`, `features/onboarding.rs`).
- Application side effects when data changes (broadcasts, analytics, menu refreshes). Those belong in `features/`.

## Invariants

- **Migrations are append-only.** `migrations.rs::MIGRATIONS` tracks `PRAGMA user_version`; never edit a shipped migration because existing databases have already run it.
- **Main-thread only.** `Db` lives on `State` and is never shared across threads (`!Send` via `rusqlite::Connection`).
- **Explicit fallback reporting.** `Db::open` (`mod.rs`) falls back to an in-memory SQLite database if `wren.sqlite` fails to open or migrate and records `Db::fell_back()`, so callers skip destructive or first-run-only actions when disk state is unavailable.

## Rules

- `db/` calls no features and no other layers (`scripts/check/boundaries.ts`), and holds no `wren` runtime types or UI strings.
