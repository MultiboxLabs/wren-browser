// The keys Wren runs: the commands Settings' Shortcuts pane lists
// (commands.rs), each with the key the user gave it or its default and who
// gets that key when a site uses it too (rows.rs), and the keys Wren keeps
// for itself (keys.rs). They go into Wren Runtime's shortcut list with each
// main menu (list.rs). A change to a command is kept (db/shortcuts.rs), sets
// the list again with the main menu, and tells every window. While the pane
// records a key, every key goes on to it, New Mini Wren's too.

mod commands;
mod keys;
mod list;
mod rows;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use serde::Serialize;
use ts_rs::TS;
use wren::{
    BrowserType, MainThread, MenuItem, Shortcut, ShortcutAction, ShortcutEvent, ShortcutModifiers,
    ShortcutMoment,
};

pub use commands::{Fixed, SwitcherStep};
pub use rows::Row;

use crate::app::State;
use crate::db::{ChosenKeys, Keys, Preference, ShortcutChanges, SpaceId};
use crate::features::analytics::{self, Event};
use crate::features::commands::{self as app_commands, FixedCommand};
use crate::features::windows::mini_wren;
use crate::ipc;

/// Which platform's modifiers, reserved keys and default shortcuts apply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform {
    Mac,
    Windows,
}

impl Platform {
    /// The platform Wren is built for.
    pub const CURRENT: Platform = if cfg!(target_os = "macos") {
        Platform::Mac
    } else {
        Platform::Windows
    };

    #[cfg(test)]
    pub const ALL: [Platform; 2] = [Platform::Mac, Platform::Windows];
}

/// The modifiers `keys` holds on the current platform, as Wren Runtime's
/// shortcut list has them.
pub fn modifiers(keys: &Keys) -> ShortcutModifiers {
    keys::modifiers(keys, Platform::CURRENT)
}

/// What the part keeps between calls.
#[derive(Default)]
pub struct Shortcuts {
    /// The places in the list set last of the entries that run in a tab's
    /// page alone (list.rs).
    tab_only: RefCell<Vec<usize>>,
    /// The shortcut list set last, for the keys a context menu shows
    /// beside its items where the platform draws its own.
    active: RefCell<Vec<Shortcut>>,
    /// The Settings window records a key for a command.
    recording: Cell<bool>,
}

/// What became of the keys asked for a command, as the page hears it.
#[derive(Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Recorded {
    /// The command has them now.
    Set,
    /// Another command has them, which this names.
    Used { by: &'static str },
    /// Wren keeps them for itself (keys.rs).
    Reserved,
}

/// What has some keys now, as the page hears it.
#[derive(Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Owner {
    /// The command this names.
    Command { id: &'static str },
    /// Wren, which keeps them for itself (keys.rs).
    Wren,
    /// Nothing: any command may have them.
    Nobody,
}

/// The shortcut list set last, with the keys the user gave.
pub fn active(state: &State) -> Vec<Shortcut> {
    state.shortcuts.active.borrow().clone()
}

/// Every command as it is now, in the table's order (commands.rs).
pub fn rows(state: &State) -> Vec<Row> {
    rows::resolve(&changes(state), Platform::CURRENT)
}

/// The key command `id` has now, if it has one.
pub fn keys_of(state: &State, id: &str) -> Option<Keys> {
    keys_in(&rows(state), id)
}

fn keys_in(rows: &[Row], id: &str) -> Option<Keys> {
    rows.iter()
        .find(|row| row.command.id == id)
        .and_then(|row| row.keys.clone())
}

fn keys_changed(before: Option<&Keys>, after: Option<&Keys>, platform: Platform) -> bool {
    match (before, after) {
        (Some(before), Some(after)) => !keys::same(before, after, platform),
        (None, None) => false,
        _ => true,
    }
}

/// Gives command `id` `keys`, or no key, unless another command has them or
/// Wren keeps them. Fails for a command the table doesn't have, or keys
/// that can't be a shortcut, which the page never asks for. A key that is not
/// the one it had is counted.
pub fn record(
    state: &Rc<State>,
    mt: MainThread,
    id: &str,
    keys: Option<Keys>,
) -> Result<Recorded, String> {
    let platform = Platform::CURRENT;
    let command = commands::command(id, platform).ok_or("No command has this ID.")?;
    let mut changes = state.db.shortcut_changes()?;
    let keys = keys.map(|keys| keys::normalize(&keys, platform));
    if let Some(keys) = &keys {
        if !keys::is_shortcut(keys) {
            return Err(format!("{keys:?} can't be a shortcut."));
        }
        if let Some(refused) = refusal(&changes, id, keys, platform) {
            return Ok(refused);
        }
    }
    let before = keys_of(state, id);
    // Its default's keys take it back to its default.
    changes.entry(id.to_owned()).or_default().keys = match keys {
        Some(keys) if keys::same(&keys, &command.keys, platform) => None,
        Some(keys) => Some(ChosenKeys::Keys(keys)),
        None => Some(ChosenKeys::None),
    };
    save(state, mt, changes)?;
    if keys_changed(before.as_ref(), keys_of(state, id).as_ref(), platform) {
        analytics::record(state, Event::ShortcutChanged);
    }
    Ok(Recorded::Set)
}

/// What has `keys` now.
pub fn owner(state: &State, keys: &Keys) -> Owner {
    owner_with(&changes(state), keys, Platform::CURRENT)
}

// What has `keys` while the commands have what `changes` gives them.
fn owner_with(changes: &ShortcutChanges, keys: &Keys, platform: Platform) -> Owner {
    if keys::is_reserved(keys, platform) {
        return Owner::Wren;
    }
    let rows = rows::resolve(changes, platform);
    match rows::holder(&rows, keys, platform) {
        Some(row) => Owner::Command { id: row.command.id },
        None => Owner::Nobody,
    }
}

// Why command `id` can't have `keys` while the others have what `changes`
// gives them, if it can't.
fn refusal(
    changes: &ShortcutChanges,
    id: &str,
    keys: &Keys,
    platform: Platform,
) -> Option<Recorded> {
    match owner_with(changes, keys, platform) {
        Owner::Wren => Some(Recorded::Reserved),
        Owner::Command { id: by } if by != id => Some(Recorded::Used { by }),
        Owner::Command { .. } | Owner::Nobody => None,
    }
}

/// Sets who gets command `id`'s key when a site uses it too. Fails for a
/// command whose key Wren always gets, which has no preference.
pub fn prefer(
    state: &Rc<State>,
    mt: MainThread,
    id: &str,
    preference: Preference,
) -> Result<(), String> {
    let command = commands::command(id, Platform::CURRENT)
        .filter(|command| command.fixed.is_none())
        .ok_or("No command with a preference has this ID.")?;
    let mut changes = state.db.shortcut_changes()?;
    changes.entry(id.to_owned()).or_default().preference =
        (preference != command.prefers).then_some(preference);
    save(state, mt, changes)
}

/// Takes command `id` back to its default key and preference.
pub fn restore_default(state: &Rc<State>, mt: MainThread, id: &str) -> Result<(), String> {
    let _ = commands::command(id, Platform::CURRENT).ok_or("No command has this ID.")?;
    let mut changes = state.db.shortcut_changes()?;
    changes.remove(id);
    save(state, mt, changes)
}

/// Starts or stops recording a key in the Settings window. While it
/// records, every key goes on to it (`passes_on`), and New Mini Wren's key
/// is the other apps', so recording ⌘W doesn't close the window and ⌥⌘N
/// opens no Mini Wren.
pub fn set_recording(state: &Rc<State>, mt: MainThread, on: bool) {
    if state.shortcuts.recording.replace(on) == on {
        return;
    }
    if on {
        mini_wren::release_key(state);
    } else {
        mini_wren::take_key(state, mt);
    }
}

/// Sets Wren Runtime's list for `menu`, the main menu just set, whose
/// Spaces menu lists `spaces`. If Wren Runtime refuses it, every command
/// has its default key, so none is lost.
pub fn set_list(state: &State, mt: MainThread, menu: &[MenuItem], spaces: &[(SpaceId, String)]) {
    let platform = Platform::CURRENT;
    let chrome = mt.default_shortcuts();
    let list = list::build(&rows(state), menu, spaces, chrome.clone(), platform);
    let list = match mt.set_shortcuts(&list.entries) {
        Ok(()) => list,
        Err(error) => {
            eprintln!("Wren took no shortcuts, and sets the default ones: {error:?}");
            let list = list::build(&rows::defaults(platform), menu, spaces, chrome, platform);
            if let Err(error) = mt.set_shortcuts(&list.entries) {
                eprintln!("Wren took no default shortcuts: {error:?}");
            }
            list
        }
    };
    state.shortcuts.tab_only.replace(list.tab_only);
    state.shortcuts.active.replace(list.entries);
}

/// Clears Wren Runtime's shortcut list (used while onboarding is open so
/// browser shortcuts are not registered before setup finishes).
pub fn clear_list(state: &State, mt: MainThread) {
    if let Err(error) = mt.set_shortcuts(&[]) {
        eprintln!("Wren could not clear shortcuts: {error:?}");
    }
    state.shortcuts.tab_only.borrow_mut().clear();
    state.shortcuts.active.borrow_mut().clear();
}

/// The tab switcher's step the key of `event` asks for, if it is one of its
/// commands' keys, and the modifiers the key holds.
pub fn switcher_step(
    state: &State,
    event: &ShortcutEvent,
) -> Option<(SwitcherStep, ShortcutModifiers)> {
    let step = switcher_step_of(&event.action)?;
    let held = state.shortcuts.active.borrow().get(event.index)?.modifiers;
    Some((step, held))
}

fn switcher_step_of(action: &ShortcutAction) -> Option<SwitcherStep> {
    match action {
        ShortcutAction::App(id) => SwitcherStep::of(id),
        ShortcutAction::Chromium(_) => None,
    }
}

/// Whether the key of `event`, an entry of the list's, goes on as if it had
/// none: to the page, or past it.
/// - Every key goes on while the Settings window records one.
/// - An entry for a tab's page alone, as Escape's are, goes on anywhere
///   else, such as in Wren's own pages.
/// - A key before the page waits for the page while a tab's page is in full
///   screen, or in an app's window, as Chrome lets a game have ⌘W there. The
///   page has it first, and the command's entry after the page runs if the
///   page leaves it. The tab switcher's keys don't wait, as their modifiers
///   could be let go meanwhile.
pub fn passes_on(state: &State, event: &ShortcutEvent) -> bool {
    if state.shortcuts.recording.get() {
        return true;
    }
    if event.tab.is_none() && state.shortcuts.tab_only.borrow().contains(&event.index) {
        return true;
    }
    event.moment == ShortcutMoment::BeforePage
        && switcher_step_of(&event.action).is_none()
        && event.browser.as_ref().is_some_and(|browser| {
            browser.fullscreen_tab().is_some()
                || matches!(
                    browser.browser_type(),
                    BrowserType::App | BrowserType::AppPopup
                )
        })
}

// Keeps `changes`, leaving out a command with none left, and does what
// follows: the main menu sets the list again, New Mini Wren's global hotkey
// refreshes whenever its resolved key changed (even indirectly when another
// command frees or claims it), and every window hears of it.
fn save(state: &Rc<State>, mt: MainThread, mut changes: ShortcutChanges) -> Result<(), String> {
    let platform = Platform::CURRENT;
    let before = keys_of(state, FixedCommand::NewMiniWren.id());
    changes.retain(|_, change| change.keys.is_some() || change.preference.is_some());
    state.db.set_shortcut_changes(&changes)?;
    app_commands::update_main_menu(state, mt);
    let updated = rows::resolve(&changes, platform);
    let after = keys_in(&updated, FixedCommand::NewMiniWren.id());
    if !state.shortcuts.recording.get() && keys_changed(before.as_ref(), after.as_ref(), platform) {
        mini_wren::take_key(state, mt);
    }
    ipc::broadcast_shortcuts(state, updated);
    Ok(())
}

// What the user changed of the commands, or nothing if it can't be read.
fn changes(state: &State) -> ShortcutChanges {
    state.db.shortcut_changes().unwrap_or_else(|error| {
        eprintln!("Wren could not read the shortcuts: {error}");
        ShortcutChanges::new()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::ShortcutChange;

    #[test]
    fn a_key_is_a_commands_wrens_or_nobodys() {
        let changes = ShortcutChanges::new();
        for platform in Platform::ALL {
            let owner = |keys: Keys| owner_with(&changes, &keys, platform);
            assert!(matches!(
                owner(Keys::new("f").primary()),
                Owner::Command { id: "find" }
            ));
            // Primary++ is Zoom In's, recorded as the key a US layout types it with,
            // and Primary+= is its active `also` fallback.
            assert!(matches!(
                owner(Keys::new("=").shift().primary()),
                Owner::Command { id: "zoom-in" }
            ));
            assert!(matches!(
                owner(Keys::new("=").primary()),
                Owner::Command { id: "zoom-in" }
            ));
            assert!(matches!(owner(Keys::new("c").primary()), Owner::Wren));
            assert!(matches!(owner(Keys::new("k").primary()), Owner::Nobody));
        }

        // macOS-specific ownership.
        let mac = |keys: Keys| owner_with(&changes, &keys, Platform::Mac);
        assert!(matches!(
            mac(Keys::new("y").primary()),
            Owner::Command { id: "history" }
        ));
        assert!(matches!(mac(Keys::new("h").primary()), Owner::Wren));
        assert!(matches!(
            mac(Keys::new("1").control()),
            Owner::Command { id: "space-1" }
        ));
        assert!(matches!(
            mac(Keys::new("=").alt().primary()),
            Owner::Command { id: "widen-page" }
        ));
        assert!(matches!(
            mac(Keys::new("_").alt().primary()),
            Owner::Command { id: "narrow-page" }
        ));
        assert!(matches!(mac(Keys::new("F11")), Owner::Nobody));

        // Windows-specific ownership and modifier canonicalization.
        let win = |keys: Keys| owner_with(&changes, &keys, Platform::Windows);
        assert!(matches!(
            win(Keys::new("f").control()),
            Owner::Command { id: "find" }
        ));
        assert!(matches!(
            win(Keys::new("h").primary()),
            Owner::Command { id: "history" }
        ));
        assert!(matches!(
            win(Keys::new("j").primary()),
            Owner::Command {
                id: "show-downloads"
            }
        ));
        assert!(matches!(
            win(Keys::new("1").alt()),
            Owner::Command { id: "space-1" }
        ));
        assert!(matches!(
            win(Keys::new("F12")),
            Owner::Command {
                id: "developer-tools"
            }
        ));
        assert!(matches!(win(Keys::new("y").primary()), Owner::Wren));
        assert!(matches!(win(Keys::new("F4").alt()), Owner::Wren));
        assert!(matches!(win(Keys::new("F11")), Owner::Wren));
        assert!(matches!(win(Keys::new("1").primary()), Owner::Wren));
        assert!(matches!(win(Keys::new("1").control()), Owner::Wren));
    }

    #[test]
    fn a_key_another_command_has_or_wren_keeps_is_refused() {
        for platform in Platform::ALL {
            let mut changes = ShortcutChanges::new();
            let refused =
                |changes: &ShortcutChanges, id, keys: Keys| refusal(changes, id, &keys, platform);
            assert!(matches!(
                refused(&changes, "print", Keys::new("f").primary()),
                Some(Recorded::Used { by: "find" })
            ));
            assert!(matches!(
                refused(&changes, "print", Keys::new("c").primary()),
                Some(Recorded::Reserved)
            ));
            // A command's own key, and a key no command has, are free.
            assert!(refused(&changes, "find", Keys::new("f").primary()).is_none());
            assert!(refused(&changes, "print", Keys::new("k").primary()).is_none());
            // A key given away is free.
            changes.insert(
                "find".into(),
                ShortcutChange {
                    keys: Some(ChosenKeys::None),
                    preference: None,
                },
            );
            assert!(refused(&changes, "print", Keys::new("f").primary()).is_none());
        }
    }

    #[test]
    fn new_mini_wren_key_change_is_detected_when_another_command_changes() {
        for platform in Platform::ALL {
            let mini_default = commands::command(FixedCommand::NewMiniWren.id(), platform)
                .unwrap()
                .keys
                .clone();
            // Suppose New Mini Wren had a custom key that collided with a newer
            // default, and another command (`print`) took New Mini Wren's default
            // key on disk, leaving New Mini Wren with no key.
            let mut before_changes = ShortcutChanges::new();
            before_changes.insert(
                FixedCommand::NewMiniWren.id().into(),
                ShortcutChange {
                    keys: Some(ChosenKeys::Keys(Keys::new("f").primary())),
                    preference: None,
                },
            );
            before_changes.insert(
                "print".into(),
                ShortcutChange {
                    keys: Some(ChosenKeys::Keys(mini_default.clone())),
                    preference: None,
                },
            );
            let before_rows = rows::resolve(&before_changes, platform);
            let before = keys_in(&before_rows, FixedCommand::NewMiniWren.id());
            assert_eq!(before, None, "{platform:?}");

            // Restoring `print` to default frees New Mini Wren's default key
            // even though `new-mini-wren` itself was not the edited command.
            let mut after_changes = before_changes.clone();
            after_changes.remove("print");
            let after_rows = rows::resolve(&after_changes, platform);
            let after = keys_in(&after_rows, FixedCommand::NewMiniWren.id());
            assert_eq!(after.as_ref(), Some(&mini_default), "{platform:?}");
            assert!(
                keys_changed(before.as_ref(), after.as_ref(), platform),
                "{platform:?}"
            );
            assert!(
                !keys_changed(after.as_ref(), after.as_ref(), platform),
                "{platform:?}"
            );
        }
    }
}
