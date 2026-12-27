# `features/profiles/`

Profile lifecycle, database synchronisation, avatar colours, default spaces and syncing Password Manager and Autofill settings across loaded profiles. See [src/main/README.md](../../README.md) for feature rules.

## Owns

- Creating, renaming and deleting profiles through single-owner funnels (`mod.rs::create_profile`, `mod.rs::delete_profile`).
- Syncing Chromium's profile list with `db/` (`mod.rs::sync`), tracking previously listed IDs on `State.profiles`, ensuring the app always has a space (`default_space`), and choosing profile avatar colours (`avatar`).
- Keeping every loaded profile's Password Manager and Autofill state aligned with `settings` (`filling.rs::set`, `filling.rs::opened`, `filling.rs::autofill_changed`).

## Does not own

- SQLite profile primitives, in `db/profiles.rs`.
- Spaces belonging to a profile, in `features/spaces.rs`.
- Profile browser windows, in `features/windows/`.
- Formatting profiles for the Library page, in `ipc/profiles.rs`.

## Invariants

- **Single-owner create and delete funnels.** All profile creation and deletion (Library, imports, onboarding) routes through `create_profile` and `delete_profile` so database sync, `filling.loaded` pruning and broadcasts stay consistent (enforced by `scripts/check/boundaries.ts`).
- **Keep spaces and menus in sync with profile changes.** Profile creates, renames and deletes broadcast updated spaces (`spaces::changed`) because the sidebar and main menu show each profile's name beside its spaces.
- **Ignore empty lists and retry failed forgets.** `sync` ignores an empty profile list so an unloaded Chromium list never forgets stored data, and retains any ID whose `db.forget_profile` failed so the next sync retries it.
- **Prune `filling.loaded` on delete and sync.** Deleted or unlisted profile IDs are dropped from `filling.loaded` so later settings pushes never reopen gone profiles.
- **Never load a profile just to push a setting.** `filling.rs::set` updates already-open profiles only; unloaded profiles pick up current settings when they open in `filling.rs::opened`.
- **Autofill changes write through `settings::update`.** When Chromium reports an autofill toggle (`filling.rs::autofill_changed`), it calls `settings::update` so persistence, other profiles and `ipc::broadcast_settings` stay in sync.
