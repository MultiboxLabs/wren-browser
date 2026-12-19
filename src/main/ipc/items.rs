// The calls a page makes for the items of its sidebar: an item moved to a
// place, or several marked ones ("items.move"), an address put at one
// ("items.add"), an item's menu ("items.menu"), and the end of a drag
// ("items.dragEnded"). The app decides what each does (items/).
// src/renderer/ipc/items.ts is the page's side.
//
// A move that makes tabs again in another profile asks the user first
// (profile_move.rs). Its items are found before it asks, as a drag's tokens
// name nothing once it is over.

use std::rc::Rc;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use wren::{MainThread, MenuItem, PageCall, WebView};

use super::{WindowRef, profile_move};
use crate::app::State;
use crate::db::PinId;
use crate::menus;
use crate::sidebar::items::menu::Subject;
use crate::sidebar::items::{self, Destination, ItemRef, carry};
use crate::windows::WindowId;

#[derive(Deserialize)]
struct Move {
    items: Vec<Moving>,
    to: Destination,
}

/// An item a move names: as the page knows it, or, dropped from another
/// window's sidebar, by the token its drag carried (sidebar/items/carry.rs).
#[derive(Deserialize)]
#[serde(untagged)]
enum Moving {
    Carried { carried: String },
    Item(ItemRef),
}

impl Moving {
    // The item it names; a token, once its drag is long over, names none.
    fn item(self, state: &State) -> Result<ItemRef, String> {
        match self {
            Moving::Carried { carried } => {
                carry::item_of(state, &carried).ok_or_else(|| "The drag has ended.".into())
            }
            Moving::Item(item) => Ok(item),
        }
    }
}

#[derive(Deserialize)]
struct Add {
    url: String,
    to: Destination,
}

/// An item whose menu is asked for, and the point in the page.
#[derive(Deserialize)]
struct MenuAt {
    #[serde(flatten)]
    of: MenuOf,
    x: f64,
    y: f64,
}

/// An item, the side of it that was pressed (of a split's two), and, if it
/// is one of several rows marked together, each of them in the sidebar's
/// order: all tabs of the list, or all pinned tabs.
#[derive(Deserialize)]
pub(super) struct MenuOf {
    item: ItemRef,
    side: usize,
    #[serde(default)]
    marked: Vec<ItemRef>,
}

/// What was chosen from an item's menu, if anything was, once the app has
/// done it; for New Folder, the folder's ID, for the page to name it.
#[derive(Serialize)]
pub(super) struct MenuChoice {
    chosen: Option<String>,
    folder: Option<PinId>,
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    // An item of the sidebar dropped at a place in it, or several marked
    // ones. Answered once it is there: a space without a Browser gets one
    // first.
    let weak = window.clone();
    let _ = web_view.handle_call("items.move", move |call| {
        let Some((moving, state, call)) = asked::<Move>(&weak, call) else {
            return;
        };
        let found: Result<Vec<ItemRef>, String> = moving
            .items
            .into_iter()
            .map(|item| item.item(&state))
            .collect();
        let found = match found {
            Ok(found) => found,
            Err(error) => return answer(call, Err(error)),
        };
        let to = moving.to;
        let crossing = match items::crossing(&state, mt, weak.id, &found, &to) {
            Ok(crossing) => crossing,
            Err(error) => return answer(call, Err(error)),
        };
        let (window, mover) = (weak.id, state.clone());
        let proceed = move |go: bool| {
            if !go {
                return answer(call, Err("The move was cancelled.".into()));
            }
            items::move_items(&mover, mt, window, found, to, move |moved| {
                answer(call, moved)
            });
        };
        profile_move::ask_before_profile_move(&state, window, crossing, proceed);
    });

    // A drag of the sidebar's items ended, wherever it was dropped: the
    // tokens it carried name nothing once it is over (sidebar/items/carry.rs).
    let weak = window.clone();
    let _ = web_view.handle("items.dragEnded", move |tokens: Vec<String>| {
        let state = weak.state()?;
        carry::renew(&state, mt, tokens);
        Ok::<(), String>(())
    });

    // An item's context menu, at the point the page names. Answered with
    // what was chosen, once the app has done it. A menu that is not shown
    // drops the call, which fails it.
    let weak = window.clone();
    let _ = web_view.handle_call("items.menu", move |call| {
        let Some((at, state, call)) = asked::<MenuAt>(&weak, call) else {
            return;
        };
        let found = menu_of(&state, mt, weak.id, &at.of).and_then(|found| {
            let window = state.windows.get(weak.id).ok_or("The window is closing.")?;
            Ok((window, found))
        });
        let (window, (subject, items)) = match found {
            Ok(found) => found,
            Err(error) => {
                let _ = call.fail(&error);
                return;
            }
        };
        let state_done = state.clone();
        let shown = super::context_menu::show_app_items(
            &state,
            mt,
            &window,
            (at.x, at.y),
            &items,
            move |chosen| {
                choose(&state_done, mt, subject, chosen, move |choice| {
                    let _ = call.answer(&choice);
                });
            },
        );
        if let Err(error) = shown {
            eprintln!("Wren showed no menu: {error}");
        }
    });

    // A web address or a file dropped on the sidebar: a tab on it in the
    // list, or an unopened pin.
    let weak = window.clone();
    let _ = web_view.handle_call("items.add", move |call| {
        let Some((adding, state, call)) = asked::<Add>(&weak, call) else {
            return;
        };
        items::add_address(&state, mt, weak.id, adding.url, adding.to, move |added| {
            answer(call, added);
        });
    });
}

/// The item the page names in window `window`, or the rows marked with it,
/// and the items of its menu.
pub(super) fn menu_of(
    state: &State,
    mt: MainThread,
    window: WindowId,
    of: &MenuOf,
) -> Result<(Subject, Vec<MenuItem>), String> {
    let subject = Subject::find(state, mt, window, &of.item, of.side, &of.marked)?;
    let items = menus::item_menu(state, &subject)?;
    Ok((subject, items))
}

/// Does what was chosen from `subject`'s menu, and calls `done` with what
/// to answer the page. What fails is logged: the page hears what
/// was chosen all the same, as the menu has closed.
pub(super) fn choose(
    state: &Rc<State>,
    mt: MainThread,
    subject: Subject,
    chosen: Option<String>,
    done: impl FnOnce(MenuChoice) + 'static,
) {
    let Some(id) = chosen else {
        return done(MenuChoice {
            chosen: None,
            folder: None,
        });
    };
    items::menu::choose(state, mt, subject, &id.clone(), move |folder| {
        let folder = match folder {
            Ok(folder) => folder,
            Err(error) => {
                eprintln!("Wren did not do what was chosen from a menu: {error}");
                None
            }
        };
        done(MenuChoice {
            chosen: Some(id),
            folder,
        });
    });
}

// What a call asks, the app's state, and the call to answer. A call that
// asks nothing the app can read, or comes as the app closes, is failed.
fn asked<V: DeserializeOwned>(
    window: &WindowRef,
    call: PageCall,
) -> Option<(V, Rc<State>, PageCall)> {
    let found = call
        .value::<V>()
        .map_err(|error| error.to_string())
        .and_then(|value| Ok((value, window.state()?)));
    match found {
        Ok((value, state)) => Some((value, state, call)),
        Err(error) => {
            let _ = call.fail(&error);
            None
        }
    }
}

fn answer(call: PageCall, result: Result<(), String>) {
    let _ = match result {
        Ok(()) => call.answer(&()),
        Err(error) => call.fail(&error),
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sidebar::items::{Side, Target};
    use serde_json::json;

    #[test]
    fn move_deserializes_untagged_carried_and_item_refs() {
        let payload: Move = serde_json::from_value(json!({
            "items": [
                { "carried": "abc123" },
                { "tab": 10 },
                { "group": "grp-1" },
                { "pin": 42 }
            ],
            "to": { "space": 2, "to": "split", "with": { "tab": 99 }, "side": "right" }
        }))
        .unwrap();
        assert_eq!(payload.items.len(), 4);
        assert!(matches!(payload.items[0], Moving::Carried { ref carried } if carried == "abc123"));
        assert!(matches!(payload.items[1], Moving::Item(ItemRef::Tab(10))));
        assert!(matches!(payload.items[2], Moving::Item(ItemRef::Group(ref g)) if g == "grp-1"));
        assert!(matches!(payload.items[3], Moving::Item(ItemRef::Pin(42))));
        assert_eq!(payload.to.space, Some(2));
        assert!(matches!(
            payload.to.target,
            Target::Split {
                with: ItemRef::Tab(99),
                side: Side::Right
            }
        ));
    }

    #[test]
    fn menu_at_defaults_marked_and_menu_choice_serializes() {
        let menu: MenuAt = serde_json::from_value(json!({
            "item": { "pin": 5 },
            "side": 0,
            "x": 12.5,
            "y": 48.0
        }))
        .unwrap();
        assert!(matches!(menu.of.item, ItemRef::Pin(5)));
        assert_eq!(menu.of.side, 0);
        assert!(menu.of.marked.is_empty());
        assert_eq!((menu.x, menu.y), (12.5, 48.0));

        let add: Add = serde_json::from_value(json!({
            "url": "https://wrenbrowser.com",
            "to": { "space": null, "to": "favorites", "index": null }
        }))
        .unwrap();
        assert_eq!(add.url, "https://wrenbrowser.com");

        let choice = MenuChoice {
            chosen: Some("new-folder".into()),
            folder: Some(15),
        };
        assert_eq!(
            serde_json::to_value(&choice).unwrap(),
            json!({ "chosen": "new-folder", "folder": 15 })
        );
    }
}
