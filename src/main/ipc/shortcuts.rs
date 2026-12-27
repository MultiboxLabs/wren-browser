// The commands' keys, which every browser window's page reads for the
// labels that show one, and the Settings window's Shortcuts pane changes
// (shortcuts/ does what follows a change); `shortcuts.onChanged` tells each of
// them of one. While a command records its key, the pane says so, so that
// the key reaches it.

use serde::Serialize;
use ts_rs::TS;
use wren::{MainThread, WebView};

use super::broadcast_with_settings_window;
use super::contract::{contract, on};
use super::page::PageRef;
use crate::app::State;
use crate::db::{Keys, Preference};
use crate::features::shortcuts::{self, Fixed, Owner, Recorded, Row};

contract! {
    /// Every command, as it is now.
    call Get = "shortcuts.get" {} -> Vec<Shortcut>;
    /// A command changed, in the Settings window.
    event Changed = "shortcuts.changed" (Vec<Shortcut>);
    /// Gives command `id` `keys`, or no key (the Settings window).
    call Record = "shortcuts.record" { id: String, keys: Option<Keys> } -> Recorded;
    /// What has `keys` now (the Settings window).
    call GetOwner = "shortcuts.owner" { keys: Keys } -> Owner;
    /// Sets who gets command `id`'s key when a site uses it too (the Settings
    /// window).
    call Prefer = "shortcuts.prefer" { id: String, preference: Preference } -> ();
    /// Takes command `id` back to its default key and preference (the Settings
    /// window).
    call RestoreDefault = "shortcuts.restoreDefault" { id: String } -> ();
    /// Says the Settings window records a key, or stopped, so that every key
    /// reaches it while it does.
    call SetRecording = "shortcuts.setRecording" { on: bool } -> ();
}

/// A command, by its ID, as it is now.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Shortcut {
    id: &'static str,
    /// Its key, or none.
    keys: Option<Keys>,
    preference: Preference,
    default_preference: Preference,
    /// Its key or its preference differs from its default.
    changed: bool,
    /// Why Wren always gets its key, so that it has no preference to choose;
    /// null if it has one.
    fixed: Option<Fixed>,
}

fn shortcuts_of(rows: Vec<Row>) -> Vec<Shortcut> {
    rows.into_iter()
        .map(|row| Shortcut {
            id: row.command.id,
            changed: row.is_changed(),
            keys: row.keys,
            preference: row.preference,
            default_preference: row.command.prefers,
            fixed: row.command.fixed,
        })
        .collect()
}

/// Any window's page: the commands as they are now.
pub fn handle(web_view: &WebView, page: &impl PageRef) {
    on(web_view, page, |page, _: Get| {
        Ok(shortcuts_of(shortcuts::rows(&*page.app()?)))
    });
}

/// The Settings window's page, which changes them.
pub fn handle_settings(web_view: &WebView, page: &impl PageRef, mt: MainThread) {
    handle(web_view, page);

    on(web_view, page, move |page, record: Record| {
        shortcuts::record(&page.app()?, mt, &record.id, record.keys)
    });

    on(web_view, page, |page, of: GetOwner| {
        Ok(shortcuts::owner(&*page.app()?, &of.keys))
    });

    on(web_view, page, move |page, prefer: Prefer| {
        shortcuts::prefer(&page.app()?, mt, &prefer.id, prefer.preference)
    });

    on(web_view, page, move |page, of: RestoreDefault| {
        shortcuts::restore_default(&page.app()?, mt, &of.id)
    });

    on(web_view, page, move |page, set: SetRecording| {
        shortcuts::set_recording(&page.app()?, mt, set.on);
        Ok(())
    });
}

/// Tells every window the commands as `rows` has them, the Settings window
/// too.
pub fn broadcast_shortcuts(state: &State, rows: Vec<Row>) {
    broadcast_with_settings_window::<Changed>(state, &shortcuts_of(rows));
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn shortcut_serializes_camel_case_and_requests_deserialize() {
        let shortcut = Shortcut {
            id: "tabs.new",
            keys: Some(Keys {
                key: "t".into(),
                primary: true,
                shift: false,
                alt: false,
                control: false,
            }),
            preference: Preference::Wren,
            default_preference: Preference::Site,
            changed: true,
            fixed: Some(Fixed::WhileHeld),
        };
        assert_eq!(
            serde_json::to_value(&shortcut).unwrap(),
            json!({
                "id": "tabs.new",
                "keys": {
                    "key": "t",
                    "primary": true,
                    "shift": false,
                    "alt": false,
                    "control": false
                },
                "preference": "wren",
                "defaultPreference": "site",
                "changed": true,
                "fixed": "whileHeld"
            })
        );

        let cleared: Record =
            serde_json::from_value(json!({ "id": "tabs.new", "keys": null })).unwrap();
        assert_eq!(cleared.id, "tabs.new");
        assert!(cleared.keys.is_none());

        let prefer: Prefer =
            serde_json::from_value(json!({ "id": "tabs.new", "preference": "site" })).unwrap();
        assert_eq!(prefer.preference, Preference::Site);
    }
}
