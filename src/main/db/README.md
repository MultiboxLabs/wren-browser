# `db/`

Pure persistence layer for state Wren stores on disk. See [src/main/README.md](../README.md) for layer rules.

## Owns

- Wren's SQLite database (`wren.sqlite`), opening it (`open.rs`), its backups (`backups.rs`) and schema migrations (`migrations.rs`), with one file per domain (`spaces`, `pins/`, `windows`, `settings`, `shortcuts`, `rows`, `profiles`, `onboarding`, `mini_wren`, `imports`, `analytics`, `theme`).
- Standalone on-disk stores kept beside SQLite, such as `sidebar.rs` (`SidebarStore`).

## Does not own

- Chromium profile data (history, cookies, extensions) or Wren Runtime types.
- Browser policy, such as profile syncing, avatar colours, default spaces or applying onboarding's first-space choice (`features/profiles/`, `features/onboarding.rs`).
- Application side effects when data changes (broadcasts, analytics, menu refreshes). Those belong in `features/`.

## Invariants

- **Migrations are append-only, and downgrades continue.** `migrations.rs::MIGRATIONS` tracks `PRAGMA user_version`; never edit a shipped migration. Stable and Beta share one data folder, so an older build that opens a database with a higher `user_version` logs a warning and continues.
- **Mark breaking migrations with `Schema::oldest`.** Keep migrations additive so older builds can still use the database. If a migration removes, renames or changes something older builds read or write, set `migrations.rs::Schema::oldest` to that migration's `user_version`. Older builds then refuse to open the database (`open.rs`) and prompt the user to update Wren instead of failing or corrupting the file.
- **One process backs up and restores.** The app opens the database before Wren Runtime ends a second launch, so only the holder of `wren.lock` (`open.rs`) copies or replaces the file. A damaged file is moved to `wren-backups/`, never deleted.
- **Row-count eviction and cascade indexes.** `rows.rs` evicts `tab_rows` by actual row count (not `max(rowid)`), and `pins_by_parent` / `pins_by_space` index `pins` foreign keys so cascading deletes stay fast.
- **Main-thread only.** `Db` lives on `State` and is never shared across threads (`!Send` via `rusqlite::Connection`).
- **Known caveat on open failure.** `Db::open` (`mod.rs`) falls back to an in-memory SQLite database if `wren.sqlite` fails to open or migrate and no backup can take its place, meaning changes in that session are not saved; `Db::fell_back()` lets callers skip destructive or first-run-only actions when disk state is unavailable. `features/recovery.rs` asks the user before such a run and says so in its windows.

## Rules

- `db/` calls no features and no other layers (`scripts/check/boundaries.ts`), and holds no `wren` runtime types or UI strings.
