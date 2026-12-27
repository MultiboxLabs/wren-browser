// The calls a page makes for the items of its sidebar. Everything that draws
// is an item: a tab of the list, a group, or a pin (a pinned tab, a favourite
// or a folder). The page says which item goes where, and the app decides what
// that does, builds each item's menu, and does what is chosen
// (sidebar/items/).

use std::rc::Rc;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use wren::{MainThread, MenuItem, WebView};

use super::WindowRef;
use super::contract::{contract, on, on_later};
use crate::app::State;
use crate::db::PinId;
use crate::menus;
use crate::sidebar::items::carry::{self, Moving};
use crate::sidebar::items::menu::Subject;
use crate::sidebar::items::{self, Destination, ItemRef};
use crate::windows::WindowId;

contract! {
    /// Moves an item to a place, or several that are marked, all tabs of the
    /// list or all pinned tabs, which land together from that place in the
    /// order given. A tab of another of the window's spaces, or of another
    /// window, moves to the destination's space first, or is made again there
    /// if the space is of another profile, once the user says it may
    /// (`profileMove`), and the window goes to that space. A private tab stays
    /// in its own profile. A group moved to the pins becomes a folder of
    /// pinned tabs. Fails where the item may not go: a group to the
    /// favourites, a folder anywhere but the pins, or anything but a tab
    /// alone, of the list or kept, onto another tab. Where one of several may
    /// not go, none go.
    call Move = "items.move" { items: Vec<Moving>, to: Destination } -> ();
    /// A drag of the sidebar's items ended, wherever it was dropped: the app
    /// renews the tokens it carried.
    call DragEnded = "items.dragEnded" { tokens: Vec<String> } -> ();
    /// Puts a web or file address dropped on the sidebar at a place: a tab on
    /// it in the list, shown, or an unopened pin among the pins or favourites.
    call Add = "items.add" { url: String, to: Destination } -> ();
    /// Shows an item's context menu at a point in the page.
    call Menu = "items.menu" { of: MenuOf, x: f64, y: f64 } -> MenuChoice;
}

/// What a menu is for: an item, a tab of the list named by the tab that was
/// pressed.
#[derive(Deserialize, TS)]
#[ts(rename = "ItemMenuOf")]
pub struct MenuOf {
    item: ItemRef,
    /// Which page of a kept tab was pressed, of a split's two.
    side: usize,
    /// If the item is one of several rows marked together, each of them, in
    /// the sidebar's order: all tabs of the list, or all pinned tabs. The menu
    /// is for them all.
    marked: Vec<ItemRef>,
}

/// What was chosen from an item's menu, once the app has done it.
#[derive(Serialize, TS)]
pub struct MenuChoice {
    /// Its ID; null for nothing. "rename" and "delete-folder" are the page's
    /// to do.
    chosen: Option<String>,
    /// For "new-folder", the folder made, for the page to name.
    folder: Option<PinId>,
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    // Answered once it is there: a space without a Browser gets one first.
    on_later(
        web_view,
        window,
        move |page, moving: Move, answer| match page.state() {
            Ok(state) => {
                items::ask_and_move(&state, mt, page.id, moving.items, moving.to, |moved| {
                    answer.give(moved)
                })
            }
            Err(error) => answer.give(Err(error.into())),
        },
    );

    on(web_view, window, move |page, ended: DragEnded| {
        carry::renew(&page.state()?, mt, ended.tokens);
        Ok(())
    });

    // A menu that is not shown drops the answer, which fails the call.
    on_later(web_view, window, move |page, at: Menu, answer| {
        let shown = page.state().map_err(String::from).and_then(|state| {
            let (subject, items) = menu_of(&state, mt, page.id, &at.of)?;
            let window = state.windows.get(page.id).ok_or("The window is closing.")?;
            let state_done = state.clone();
            let done = move |chosen| {
                choose(&state_done, mt, subject, chosen, move |choice| {
                    answer.give(Ok(choice));
                });
            };
            super::show_menu(&state, mt, &window, (at.x, at.y), &items, None, done)
        });
        if let Err(error) = shown {
            eprintln!("Wren showed no menu: {error}");
        }
    });

    on_later(
        web_view,
        window,
        move |page, adding: Add, answer| match page.state() {
            Ok(state) => {
                items::add_address(&state, mt, page.id, adding.url, adding.to, move |added| {
                    answer.give(added);
                });
            }
            Err(error) => answer.give(Err(error.into())),
        },
    );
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
    fn menu_deserializes_and_menu_choice_serializes() {
        let menu: Menu = serde_json::from_value(json!({
            "of": { "item": { "pin": 5 }, "side": 0, "marked": [] },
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
