// The favourites and pins a window's page draws, and what it changes of them
// (pins/). The page reads them for a space, and hears "pins.changed" when
// any window changes any, or "pins.used" when only a pin's last use did.

use serde::{Deserialize, Serialize};
use wren::{MainThread, WebView};

use super::{WindowRef, with_browser, with_window};
use crate::app::State;
use crate::db::{PinId, PinKind, PinLayout, PinPage, PinRow, SpaceId};
use crate::pages::icons::Icons;
use crate::pins;
use crate::windows::Place;

/// A pin as the page draws it.
#[derive(Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum Pin {
    Tab {
        id: PinId,
        name: Option<String>,
        page: Page,
        /// When it was last used, in milliseconds since the epoch.
        #[serde(rename = "lastActive")]
        last_active: i64,
    },
    Split {
        id: PinId,
        name: Option<String>,
        pages: [Page; 2],
        layout: Layout,
        ratio: f64,
        #[serde(rename = "lastActive")]
        last_active: i64,
    },
    Folder {
        id: PinId,
        name: Option<String>,
        open: bool,
        items: Vec<Pin>,
    },
}

/// A pin's page; its favicon by the ID the page asks for it by (`iconUrl`).
#[derive(Serialize)]
struct Page {
    url: String,
    title: String,
    favicon: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
enum Layout {
    SideBySide,
    Stacked,
}

/// What a space shows: its profile's favourites, and its own pins.
#[derive(Serialize)]
struct Pins {
    favorites: Vec<Pin>,
    pinned: Vec<Pin>,
}

/// What "pins.used" says: a pin's last use, which changes as its tabs are
/// switched to and from, more often than anything else of it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Used {
    pin: PinId,
    /// In milliseconds since the epoch, as a pin's `last_active` is.
    last_active: i64,
}

#[derive(Deserialize)]
struct Rename {
    id: PinId,
    /// None, or nothing but spaces: the page's title names it again.
    name: Option<String>,
}

/// A folder to make among a space's pins.
#[derive(Deserialize)]
struct NewFolder {
    space: SpaceId,
    parent: Option<PinId>,
    /// None: last.
    index: Option<usize>,
}

/// One of an open pin's tabs: its only one, or a split's first or second.
#[derive(Deserialize)]
struct PinSide {
    id: PinId,
    side: usize,
}

#[derive(Deserialize)]
struct SetOpen {
    id: PinId,
    open: bool,
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    // A space's favourites and pins; null for the window's profile's
    // favourites, in a window on a profile.
    let weak = window.clone();
    let _ = web_view.handle("pins.list", move |space: Option<SpaceId>| {
        let state = weak.state()?;
        match space {
            Some(space) => space_pins(&state, space),
            None => with_window(&weak, |found| profile_pins(&state, found.place())),
        }
    });

    // Makes a folder named "New Folder", and answers its ID.
    let weak = window.clone();
    let _ = web_view.handle("pins.newFolder", move |new: NewFolder| {
        let state = weak.state()?;
        pins::new_folder(&state, new.space, new.parent, new.index)
    });

    let weak = window.clone();
    let _ = web_view.handle("pins.rename", move |rename: Rename| {
        let state = weak.state()?;
        pins::rename(&state, rename.id, rename.name.as_deref())
    });

    // Opens a folder, or closes it.
    let weak = window.clone();
    let _ = web_view.handle("pins.setOpen", move |set: SetOpen| {
        let state = weak.state()?;
        pins::set_folder_open(&state, set.id, set.open)
    });

    // Deletes a pin, and a folder's with it, closing their tabs.
    let weak = window.clone();
    let _ = web_view.handle("pins.delete", move |id: PinId| {
        let state = weak.state()?;
        pins::delete(&state, id)
    });

    // Opens a pin in the window's place, or selects its tab if it is open.
    // A place without a Browser gets one first.
    let weak = window.clone();
    let _ = web_view.handle_call("pins.open", move |call| {
        let found = call
            .value::<PinId>()
            .map_err(|error| error.to_string())
            .and_then(|id| Ok((weak.state()?, id)));
        let (state, id) = match found {
            Ok(found) => found,
            Err(error) => {
                let _ = call.fail(&error);
                return;
            }
        };
        let opened = with_window(&weak, |window| {
            pins::open_in(&state, mt, window, id, move |opened| answer(call, opened));
            Ok(())
        });
        if let Err(error) = opened {
            eprintln!("Wren opened no pin: {error}");
        }
    });

    // Takes an open pin's tab back to the pin's page.
    let weak = window.clone();
    let _ = web_view.handle("pins.back", move |at: PinSide| {
        with_browser(&weak, |_, browser| {
            let state = weak.state()?;
            pins::back(&state, browser, at.id, at.side)
        })
    });

    // Closes an open pin's tabs, leaving it unopened.
    let weak = window.clone();
    let _ = web_view.handle("pins.close", move |id: PinId| {
        with_browser(&weak, |_, browser| {
            let state = weak.state()?;
            pins::close(&state, browser, id)
        })
    });
}

// Answers a call with what was done, or why not.
fn answer(call: wren::PageCall, result: Result<(), String>) {
    let _ = match result {
        Ok(()) => call.answer(&()),
        Err(error) => call.fail(&error),
    };
}

/// Tells every window's page that pins changed, to read them again.
pub fn broadcast_pins(state: &State) {
    for window in state.windows.all() {
        let _ = window.page.web_view.send("pins.changed", &());
    }
}

/// Tells every window's page that pin `pin` was last used at `at`, in
/// seconds since the epoch, when that is all that changed of it.
pub fn broadcast_pin_used(state: &State, pin: PinId, at: i64) {
    let used = Used {
        pin,
        last_active: millis(at),
    };
    for window in state.windows.all() {
        let _ = window.page.web_view.send("pins.used", &used);
    }
}

fn space_pins(state: &State, space: SpaceId) -> Result<Pins, String> {
    let profile = state.db.space(space)?.ok_or("That space is gone.")?.profile;
    Ok(Pins {
        favorites: pins(&state.pages.icons, state.db.favorites(&profile)?),
        pinned: pins(&state.pages.icons, state.db.space_pins(space)?),
    })
}

// A window on a profile shows its favourites, and has no pins; an
// off-the-record one has neither.
fn profile_pins(state: &State, place: Option<Place>) -> Result<Pins, String> {
    let favorites = match place {
        Some(Place::Profile {
            id,
            off_the_record: false,
        }) => pins(&state.pages.icons, state.db.favorites(&id)?),
        _ => Vec::new(),
    };
    Ok(Pins {
        favorites,
        pinned: Vec::new(),
    })
}

fn pins(icons: &Icons, rows: Vec<PinRow>) -> Vec<Pin> {
    rows.into_iter().map(|row| pin(icons, row)).collect()
}

fn pin(icons: &Icons, row: PinRow) -> Pin {
    let PinRow {
        id,
        name,
        kind,
        last_active,
    } = row;
    let last_active = millis(last_active);
    match kind {
        PinKind::Tab(page) => Pin::Tab {
            id,
            name,
            page: drawn(icons, page),
            last_active,
        },
        PinKind::Split {
            first,
            second,
            layout,
            ratio,
        } => Pin::Split {
            id,
            name,
            pages: [drawn(icons, first), drawn(icons, second)],
            layout: match layout {
                PinLayout::SideBySide => Layout::SideBySide,
                PinLayout::Stacked => Layout::Stacked,
            },
            ratio,
            last_active,
        },
        PinKind::Folder { open, items } => Pin::Folder {
            id,
            name,
            open,
            items: pins(icons, items),
        },
    }
}

// A time in seconds since the epoch, in milliseconds, as the page's `Date`
// takes it.
fn millis(seconds: i64) -> i64 {
    seconds * 1000
}

fn drawn(icons: &Icons, page: PinPage) -> Page {
    Page {
        url: page.url,
        title: page.title,
        favicon: page.favicon.map(|png| icons.id(png)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn pin_variants_serialize_with_kind_tag_and_camel_case_fields() {
        let icons = Icons::default();
        let tab = pin(
            &icons,
            PinRow {
                id: 1,
                name: Some("Mail".into()),
                kind: PinKind::Tab(PinPage {
                    url: "https://mail.test".into(),
                    title: "Inbox".into(),
                    favicon: None,
                }),
                last_active: 12,
            },
        );
        assert_eq!(
            serde_json::to_value(&tab).unwrap(),
            json!({
                "kind": "tab",
                "id": 1,
                "name": "Mail",
                "page": { "url": "https://mail.test", "title": "Inbox", "favicon": null },
                "lastActive": 12000
            })
        );

        let split = pin(
            &icons,
            PinRow {
                id: 2,
                name: None,
                kind: PinKind::Split {
                    first: PinPage {
                        url: "https://a.test".into(),
                        title: "A".into(),
                        favicon: None,
                    },
                    second: PinPage {
                        url: "https://b.test".into(),
                        title: "B".into(),
                        favicon: None,
                    },
                    layout: PinLayout::SideBySide,
                    ratio: 0.4,
                },
                last_active: 5,
            },
        );
        assert_eq!(
            serde_json::to_value(&split).unwrap(),
            json!({
                "kind": "split",
                "id": 2,
                "name": null,
                "pages": [
                    { "url": "https://a.test", "title": "A", "favicon": null },
                    { "url": "https://b.test", "title": "B", "favicon": null }
                ],
                "layout": "sideBySide",
                "ratio": 0.4,
                "lastActive": 5000
            })
        );

        let folder = pin(
            &icons,
            PinRow {
                id: 3,
                name: Some("Work".into()),
                kind: PinKind::Folder {
                    open: false,
                    items: vec![],
                },
                last_active: 0,
            },
        );
        assert_eq!(
            serde_json::to_value(&folder).unwrap(),
            json!({ "kind": "folder", "id": 3, "name": "Work", "open": false, "items": [] })
        );

        let used = Used {
            pin: 7,
            last_active: millis(99),
        };
        assert_eq!(
            serde_json::to_value(&used).unwrap(),
            json!({ "pin": 7, "lastActive": 99000 })
        );
    }

    #[test]
    fn pin_request_payloads_deserialize_optional_fields() {
        let rename: Rename = serde_json::from_value(json!({ "id": 4, "name": null })).unwrap();
        assert_eq!(rename.id, 4);
        assert_eq!(rename.name, None);

        let new_folder: NewFolder =
            serde_json::from_value(json!({ "space": 2, "parent": 9, "index": null })).unwrap();
        assert_eq!(
            (new_folder.space, new_folder.parent, new_folder.index),
            (2, Some(9), None)
        );

        let side: PinSide = serde_json::from_value(json!({ "id": 8, "side": 1 })).unwrap();
        assert_eq!((side.id, side.side), (8, 1));

        let set_open: SetOpen = serde_json::from_value(json!({ "id": 3, "open": true })).unwrap();
        assert_eq!((set_open.id, set_open.open), (3, true));
    }
}
