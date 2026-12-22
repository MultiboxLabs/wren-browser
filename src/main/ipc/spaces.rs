// The user's spaces: listing, making, changing, ordering and deleting them,
// each done by spaces.rs, and the menu of one. The Library and the sidebar's
// space switcher show them.

use serde::Deserialize;
use wren::{MainThread, WebView};

use super::{MenuPoint, WindowRef, asked, with_window};
use crate::app::State;
use crate::db::{NewSpace, SpaceChange, SpaceId};
use crate::menus;
use crate::spaces;

/// A space to make: whose it is, then what it has.
#[derive(Deserialize)]
struct Create {
    profile: String,
    #[serde(flatten)]
    space: NewSpace,
}

#[derive(Deserialize)]
struct Move {
    id: SpaceId,
    index: usize,
}

#[derive(Deserialize)]
struct Update {
    id: SpaceId,
    #[serde(flatten)]
    change: SpaceChange,
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    let weak = window.clone();
    let _ = web_view.handle("spaces.list", move |()| weak.state()?.db.list_spaces());

    // Makes a space at the end of its profile's, and answers with it.
    let weak = window.clone();
    let _ = web_view.handle("spaces.create", move |create: Create| {
        let state = weak.state()?;
        spaces::create(&state, mt, &create.profile, create.space)
    });

    // Changes what it is given of a space, and answers with it as it is now.
    let weak = window.clone();
    let _ = web_view.handle("spaces.update", move |update: Update| {
        let state = weak.state()?;
        spaces::update(&state, update.id, update.change)
    });

    // Moves a space to its place among every space, of any profile.
    let weak = window.clone();
    let _ = web_view.handle("spaces.move", move |moved: Move| {
        let state = weak.state()?;
        spaces::reorder(&state, moved.id, moved.index)
    });

    // Fails for the app's last space, and when a page's "Leave site?" keeps
    // it. Its Browsers close with their tabs first; then the windows on it
    // move to another of the profile's, or with none left, to the space used
    // last.
    let weak = window.clone();
    let _ = web_view.handle_call("spaces.delete", move |call| {
        let Some((id, state, call)) = asked::<SpaceId>(&weak, call) else {
            return;
        };
        spaces::delete(&state, id, move |result| {
            let _ = match result {
                Ok(()) => call.answer_json(None),
                Err(error) => call.fail(&error),
            };
        });
    });

    // A space's menu, at a point in the page; answers with the item chosen,
    // which the page does. It needs no Browser, as a space may have none. A
    // menu that is not shown drops the call, which fails it.
    let weak = window.clone();
    let _ = web_view.handle_call("spaces.menu", move |call| {
        let Some((at, state, call)) = asked::<MenuPoint>(&weak, call) else {
            return;
        };
        let shown = with_window(&weak, |found| {
            let items = menus::space_menu_items();
            let done = move |chosen: Option<String>| {
                let _ = call.answer(&chosen);
            };
            super::show_menu(&state, mt, found, (at.x, at.y), &items, None, done)
        });
        if let Err(error) = shown {
            eprintln!("Wren showed no menu: {error}");
        }
    });
}

/// Tells every window's page that the spaces changed, to read them again.
pub fn broadcast_spaces(state: &State) {
    for window in state.windows.all() {
        let _ = window.page.web_view.send("spaces.changed", &());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn space_ipc_payloads_deserialize_flattened_fields() {
        let create: Create = serde_json::from_value(json!({
            "profile": "default",
            "name": "Personal",
            "icon": "lucide:home",
            "theme": {
                "primary": { "hue": 0.5, "saturation": 0.6, "brightness": 0.7 },
                "colors": 1,
                "wheel": "complimentary",
                "appearance": "auto",
                "intensity": 0.8,
                "noise": 0.0,
                "texture": "grain"
            }
        }))
        .unwrap();
        assert_eq!(create.profile, "default");
        assert_eq!(create.space.name, "Personal");

        let moved: Move = serde_json::from_value(json!({ "id": 3, "index": 1 })).unwrap();
        assert_eq!((moved.id, moved.index), (3, 1));

        let update: Update = serde_json::from_value(json!({
            "id": 3,
            "name": "Renamed"
        }))
        .unwrap();
        assert_eq!(update.id, 3);
        assert_eq!(update.change.name.as_deref(), Some("Renamed"));
        assert!(update.change.icon.is_none());
        assert!(update.change.theme.is_none());
    }
}
