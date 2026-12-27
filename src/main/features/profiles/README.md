# `features/profiles/`

Profile management and syncing Password Manager and Autofill settings across loaded profiles. See [src/main/README.md](../../README.md) for feature rules.

## Owns

- Creating, renaming and deleting profiles (`mod.rs`).
- Reacting when the profile list changes or a profile opens (`mod.rs`).
- Keeping every loaded profile's Password Manager and Autofill state aligned with `settings` (`filling.rs::set`, `filling.rs::opened`, `filling.rs::autofill_changed`).

## Does not own

- Spaces belonging to a profile, in `features/spaces.rs`.
- Profile browser windows, in `features/windows/`.
- Formatting profiles for the Library page, in `ipc/`.

## Invariants

- **Never load a profile just to push a setting.** `filling.rs::set` updates already-open profiles only; unloaded profiles pick up current settings when they open in `filling.rs::opened` (enforced by review).
- **Keep spaces and menus in sync with profile changes.** Profile creates, renames and deletes broadcast updated spaces because the sidebar and main menu show each profile's name beside its spaces (enforced by review).
- **Autofill changes write through `settings::update`.** When Chromium reports an autofill toggle (`filling.rs::autofill_changed`), it calls `settings::update` so persistence, other profiles and `ipc::broadcast_settings` stay in sync (enforced by review).
