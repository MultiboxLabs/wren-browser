// The calls a page makes for the items of its sidebar: an item moved to a
// place, or several marked ones ("items.move"), an address put at one
// ("items.add"), an item's menu ("items.menu"), and the end of a drag
// ("items.dragEnded"). The app decides what each does (items/).
// src/renderer/ipc/items.ts is the page's side.

use std::rc::Rc;

use serde::{Deserialize, Serialize};
use wren::{MainThread, MenuItem, PageCall, WebView};

use super::{WindowRef, asked};
use crate::app::State;
use crate::db::PinId;
use crate::menus;
use crate::sidebar::items::carry::{self, Moving};
use crate::sidebar::items::menu::Subject;
use crate::sidebar::items::{self, Destination, ItemRef};
use crate::windows::WindowId;

#[derive(Deserialize)]
struct Move {
    items: Vec<Moving>,
    to: Destination,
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
        items::ask_and_move(&state, mt, weak.id, moving.items, moving.to, |moved| {
            answer(call, moved);
        });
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
        let shown = super::show_menu(
            &state,
            mt,
            &window,
            (at.x, at.y),
            &items,
            None,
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
