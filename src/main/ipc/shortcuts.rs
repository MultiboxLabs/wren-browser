// The commands' keys, which every browser window's page reads for the
// labels that show one, and the Settings window's Shortcuts pane changes
// (shortcuts/ does what follows a change); `shortcuts.changed` tells each of
// them of one. While a command records its key, the pane says so, so that
// the key reaches it. src/renderer/ipc/shortcuts.ts is the pages' side.

use serde::{Deserialize, Serialize};
use wren::{MainThread, WebView};

use super::broadcast_with_settings_window;
use super::window::PageRef;
use crate::app::State;
use crate::db::{Keys, Preference};
use crate::shortcuts::{self, Owner, Recorded, Row};

/// A command as the page shows it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Shortcut {
    id: &'static str,
    keys: Option<Keys>,
    preference: Preference,
    default_preference: Preference,
    /// Its key or its preference differs from its default.
    changed: bool,
    /// Its key works in every app, so it has no preference to choose.
    in_every_app: bool,
}

fn shortcuts_of(rows: Vec<Row>) -> Vec<Shortcut> {
    rows.into_iter()
        .map(|row| Shortcut {
            id: row.command.id,
            changed: row.is_changed(),
            keys: row.keys,
            preference: row.preference,
            default_preference: row.command.prefers,
            in_every_app: row.command.in_every_app,
        })
        .collect()
}

#[derive(Deserialize)]
struct Record {
    id: String,
    keys: Option<Keys>,
}

#[derive(Deserialize)]
struct Prefer {
    id: String,
    preference: Preference,
}

/// Any window's page: the commands as they are now.
pub fn handle(web_view: &WebView, page: &impl PageRef) {
    let page = page.clone();
    let _ = web_view.handle("shortcuts.get", move |()| {
        let state = page.app()?;
        Ok::<_, String>(shortcuts_of(shortcuts::rows(&state)))
    });
}

/// The Settings window's page, which changes them.
pub fn handle_settings(web_view: &WebView, page: &impl PageRef, mt: MainThread) {
    handle(web_view, page);

    let weak = page.clone();
    let _ = web_view.handle(
        "shortcuts.record",
        move |record: Record| -> Result<Recorded, String> {
            shortcuts::record(&weak.app()?, mt, &record.id, record.keys)
        },
    );

    let weak = page.clone();
    let _ = web_view.handle("shortcuts.owner", move |keys: Keys| {
        let state = weak.app()?;
        Ok::<Owner, String>(shortcuts::owner(&state, &keys))
    });

    let weak = page.clone();
    let _ = web_view.handle("shortcuts.prefer", move |prefer: Prefer| {
        shortcuts::prefer(&weak.app()?, mt, &prefer.id, prefer.preference)
    });

    let weak = page.clone();
    let _ = web_view.handle("shortcuts.restoreDefault", move |id: String| {
        shortcuts::restore_default(&weak.app()?, mt, &id)
    });

    let weak = page.clone();
    let _ = web_view.handle("shortcuts.setRecording", move |on: bool| {
        shortcuts::set_recording(&weak.app()?, mt, on);
        Ok::<(), String>(())
    });
}

/// Tells every window the commands as `rows` has them, the Settings window
/// too.
pub fn broadcast_shortcuts(state: &State, rows: Vec<Row>) {
    broadcast_with_settings_window(state, "shortcuts.changed", &shortcuts_of(rows));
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
            in_every_app: false,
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
                "inEveryApp": false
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
