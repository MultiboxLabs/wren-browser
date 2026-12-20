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
use wren::{
    BrowserType, MainThread, MenuItem, Shortcut, ShortcutEvent, ShortcutModifiers, ShortcutMoment,
};

pub use rows::Row;

use commands::Command;

use crate::app::State;
use crate::db::{ChosenKeys, Keys, Preference, ShortcutChanges, SpaceId};
use crate::ipc;
use crate::menus;
use crate::windows::mini_wren;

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
    /// The active shortcut list set last, for showing live key labels in the
    /// Windows app menu.
    active: RefCell<Vec<Shortcut>>,
    /// The Settings window records a key for a command.
    recording: Cell<bool>,
}

/// What became of the keys asked for a command, as the page hears it.
#[derive(Serialize)]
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
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Owner {
    /// The command this names.
    Command { id: &'static str },
    /// Wren, which keeps them for itself (keys.rs).
    Wren,
    /// Nothing: any command may have them.
    Nobody,
}

/// Every command as it is now, in the table's order (commands.rs).
pub fn rows(state: &State) -> Vec<Row> {
    rows::resolve(&changes(state), Platform::CURRENT)
}

/// The key command `id` has now, if it has one.
pub fn keys_of(state: &State, id: &str) -> Option<Keys> {
    rows(state)
        .into_iter()
        .find(|row| row.command.id == id)
        .and_then(|row| row.keys)
}

/// Gives command `id` `keys`, or no key, unless another command has them or
/// Wren keeps them. Fails for a command the table doesn't have, or keys
/// that can't be a shortcut, which the page never asks for.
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
    // Its default's keys take it back to its default.
    changes.entry(id.to_owned()).or_default().keys = match keys {
        Some(keys) if keys::same(&keys, &command.keys, platform) => None,
        Some(keys) => Some(ChosenKeys::Keys(keys)),
        None => Some(ChosenKeys::None),
    };
    save(state, mt, command, changes)?;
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
/// command whose key works in every app, which has no preference.
pub fn prefer(
    state: &Rc<State>,
    mt: MainThread,
    id: &str,
    preference: Preference,
) -> Result<(), String> {
    let command = commands::command(id, Platform::CURRENT)
        .filter(|command| !command.in_every_app)
        .ok_or("No command with a preference has this ID.")?;
    let mut changes = state.db.shortcut_changes()?;
    changes.entry(id.to_owned()).or_default().preference =
        (preference != command.prefers).then_some(preference);
    save(state, mt, command, changes)
}

/// Takes command `id` back to its default key and preference.
pub fn restore_default(state: &Rc<State>, mt: MainThread, id: &str) -> Result<(), String> {
    let command = commands::command(id, Platform::CURRENT).ok_or("No command has this ID.")?;
    let mut changes = state.db.shortcut_changes()?;
    changes.remove(id);
    save(state, mt, command, changes)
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

/// Human-readable shortcut label for `action` on Windows (e.g. `"Ctrl+T"`),
/// reading from the active shortcut list so user customisations stay in sync.
#[cfg(not(target_os = "macos"))]
pub fn label_for(state: &State, action: &wren::ShortcutAction) -> Option<String> {
    let entries = state.shortcuts.active.borrow();
    let entry = entries.iter().find(|entry| &entry.action == action)?;
    Some(format_windows_shortcut(&entry.key, entry.modifiers))
}

#[cfg(not(target_os = "macos"))]
pub fn format_windows_shortcut(key: &str, modifiers: ShortcutModifiers) -> String {
    let mut parts = Vec::with_capacity(4);
    if modifiers.contains(ShortcutModifiers::PRIMARY)
        || modifiers.contains(ShortcutModifiers::CONTROL)
    {
        parts.push("Ctrl");
    }
    if modifiers.contains(ShortcutModifiers::ALT) {
        parts.push("Alt");
    }
    if modifiers.contains(ShortcutModifiers::SHIFT) {
        parts.push("Shift");
    }
    let key_label: String = match key {
        "ArrowUp" => "Up".into(),
        "ArrowDown" => "Down".into(),
        "ArrowLeft" => "Left".into(),
        "ArrowRight" => "Right".into(),
        "Tab" => "Tab".into(),
        "Enter" => "Enter".into(),
        "Escape" => "Esc".into(),
        other if other.len() == 1 => other.to_uppercase(),
        other => other.into(),
    };
    parts.push(&key_label);
    parts.join("+")
}

/// Whether the key of `event`, an entry of the list's, goes on as if it had
/// none: to the page, or past it.
/// - Every key goes on while the Settings window records one.
/// - An entry for a tab's page alone, as Escape's are, goes on anywhere
///   else, such as in Wren's own pages.
/// - A key before the page waits for the page while a tab's page is in full
///   screen, or in an app's window, as Chrome lets a game have ⌘W there. The
///   page has it first, and the command's entry after the page runs if the
///   page leaves it.
pub fn passes_on(state: &State, event: &ShortcutEvent) -> bool {
    if state.shortcuts.recording.get() {
        return true;
    }
    if event.tab.is_none() && state.shortcuts.tab_only.borrow().contains(&event.index) {
        return true;
    }
    event.moment == ShortcutMoment::BeforePage
        && event.browser.as_ref().is_some_and(|browser| {
            browser.fullscreen_tab().is_some()
                || matches!(
                    browser.browser_type(),
                    BrowserType::App | BrowserType::AppPopup
                )
        })
}

// Keeps `changes`, leaving out a command with none left, and does what
// follows from a change to `command`: the main menu sets the list again,
// New Mini Wren's key in other apps follows its command, and every window
// hears of it.
fn save(
    state: &Rc<State>,
    mt: MainThread,
    command: &Command,
    mut changes: ShortcutChanges,
) -> Result<(), String> {
    changes.retain(|_, change| change.keys.is_some() || change.preference.is_some());
    state.db.set_shortcut_changes(&changes)?;
    menus::update_main_menu(state, mt);
    if command.id == menus::NEW_MINI_WREN && !state.shortcuts.recording.get() {
        mini_wren::take_key(state, mt);
    }
    ipc::broadcast_shortcuts(state, rows(state));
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
            // Primary++ is Zoom In's, recorded as the key a US layout types it with.
            assert!(matches!(
                owner(Keys::new("=").shift().primary()),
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
        assert!(matches!(win(Keys::new("y").primary()), Owner::Wren));
        assert!(matches!(win(Keys::new("F4").alt()), Owner::Wren));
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
}
