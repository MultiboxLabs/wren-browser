// The favourites and pins a window's page draws, and what it changes of them
// (pins/). The page reads them for a space, and hears `pins.onChanged` when
// any window changes any, `pins.onUsed` when only a pin's last use did, or
// `pins.onLook` when only the look of one of its pages did.

use serde::Serialize;
use ts_rs::TS;
use wren::{MainThread, WebView};

use super::contract::{contract, on, on_later_try};
use super::{WindowRef, broadcast, with_browser, with_window};
use crate::app::State;
use crate::db::{PinId, PinKind, PinLayout, PinPage, PinRow, SpaceId};
use crate::features::pins;
use crate::features::windows::Place;
use crate::pages::icons::Icons;

contract! {
    /// A space's favourites and pins; null for the favourites of the profile a
    /// window on one shows.
    call List = "pins.list" { space: Option<SpaceId> } -> Pins;
    /// Pins changed, here or in another window: read them again.
    event Changed = "pins.changed" (());
    /// Only a pin's last use changed, as its tab was switched to or from:
    /// nothing need be read again.
    event LastUsed = "pins.used" (Used);
    /// Only a pin's page's title or favicon changed, as its tab's did: nothing
    /// need be read again.
    event LookChanged = "pins.look" (Look);
    /// Makes a folder named "New Folder" among a space's pins, at the top or in
    /// `parent`, at `index` (null: last), and answers its ID.
    call NewFolder = "pins.newFolder" {
        space: SpaceId,
        parent: Option<PinId>,
        index: Option<usize>
    } -> PinId;
    /// Names a pin; null, or nothing but spaces, lets a tab or a split go by
    /// its page's title again. A folder keeps a name.
    call Rename = "pins.rename" { id: PinId, name: Option<String> } -> ();
    /// Opens a pin in the window's space, or selects its tab if it is open.
    call Open = "pins.open" { id: PinId } -> ();
    /// Takes an open pin's tab on `side`, its only one or a split's first or
    /// second, back to the pin's page.
    call Back = "pins.back" { id: PinId, side: usize } -> ();
    /// Closes an open pin's tabs, leaving it unopened.
    call Close = "pins.close" { id: PinId } -> ();
    /// Opens a folder, or closes it.
    call SetOpen = "pins.setOpen" { id: PinId, open: bool } -> ();
    /// Deletes a pin, and what is in it if it is a folder, closing their tabs.
    call Delete = "pins.delete" { id: PinId } -> ();
}

/// A tab, a split or a folder the user keeps: a favourite, or one of a space's
/// pins.
#[derive(Serialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Pin {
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
        /// The first page's share, between 0 and 1.
        ratio: f64,
        #[serde(rename = "lastActive")]
        last_active: i64,
    },
    /// Only ever among a space's pins.
    Folder {
        id: PinId,
        name: String,
        open: bool,
        items: Vec<Pin>,
    },
}

/// A page a pin opens on, as it was when last seen.
#[derive(Serialize, TS)]
#[ts(rename = "PinPage")]
pub struct Page {
    url: String,
    title: String,
    /// Its favicon's icon ID (`iconUrl`), if it has one.
    favicon: Option<String>,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "PinLayout")]
pub enum Layout {
    SideBySide,
    Stacked,
}

/// What a space shows: its profile's favourites, and its own pins.
#[derive(Serialize, TS)]
pub struct Pins {
    favorites: Vec<Pin>,
    pinned: Vec<Pin>,
}

/// A pin's last use, which changes as its tabs are
/// switched to and from, more often than anything else of it.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "PinUsed")]
pub struct Used {
    pin: PinId,
    /// In milliseconds since the epoch, as a pin's `last_active` is.
    last_active: i64,
}

/// A pin's page as its tab shows it now, whose title may change many times a
/// minute.
#[derive(Serialize, TS)]
#[ts(rename = "PinLook")]
pub struct Look {
    pin: PinId,
    /// Which of the pin's pages: 0, or 1 for a split's second.
    side: usize,
    page: Page,
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    on(web_view, window, |page, of: List| {
        let state = page.state()?;
        let listed = match of.space {
            Some(space) => pins::list(&state, Some(Place::Space(space)))?,
            None => with_window(page, |window| pins::list(&state, window.place()))?,
        };
        Ok(Pins {
            favorites: pins(&state.pages.icons, listed.favorites),
            pinned: pins(&state.pages.icons, listed.pinned),
        })
    });

    on(web_view, window, |page, new: NewFolder| {
        pins::new_folder(&*page.state()?, new.space, new.parent, new.index)
    });

    on(web_view, window, |page, rename: Rename| {
        pins::rename(&*page.state()?, rename.id, rename.name.as_deref())
    });

    on(web_view, window, |page, set: SetOpen| {
        pins::set_folder_open(&*page.state()?, set.id, set.open)
    });

    on(web_view, window, |page, of: Delete| {
        pins::delete(&*page.state()?, of.id)
    });

    // A place without a Browser gets one first.
    on_later_try(web_view, window, move |page, of: Open, answer| {
        with_window(page, |window| {
            let state = page.state()?;
            pins::open_in(&state, mt, window, of.id, move |opened| answer.give(opened));
            Ok(())
        })
    });

    on(web_view, window, |page, of: Back| {
        with_browser(page, |_, browser| {
            pins::back(&*page.state()?, browser, of.id, of.side)
        })
    });

    on(web_view, window, |page, of: Close| {
        with_browser(page, |_, browser| {
            pins::close(&*page.state()?, browser, of.id)
        })
    });
}

/// Tells every window's page that pins changed, to read them again.
pub fn broadcast_pins(state: &State) {
    broadcast::<Changed>(state, &());
}

/// Tells every window's page that pin `pin` was last used at `at`, in
/// seconds since the epoch, when that is all that changed of it.
pub fn broadcast_pin_used(state: &State, pin: PinId, at: i64) {
    let used = Used {
        pin,
        last_active: millis(at),
    };
    broadcast::<LastUsed>(state, &used);
}

/// Tells every window's page how open pin `pin`'s page on `side` looks now, when
/// that is all that changed of it.
pub fn broadcast_pin_look(state: &State, pin: PinId, side: usize) {
    let page = pins::kept_page(state, pin, side);
    if let Some(page) = page.map(|page| drawn(&state.pages.icons, page)) {
        broadcast::<LookChanged>(state, &Look { pin, side, page });
    }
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
            name: name.unwrap_or_default(),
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

        let look = Look {
            pin: 7,
            side: 1,
            page: drawn(
                &icons,
                PinPage {
                    url: "https://mail.test".into(),
                    title: "Inbox (2)".into(),
                    favicon: None,
                },
            ),
        };
        assert_eq!(
            serde_json::to_value(&look).unwrap(),
            json!({
                "pin": 7,
                "side": 1,
                "page": { "url": "https://mail.test", "title": "Inbox (2)", "favicon": null }
            })
        );
    }

    #[test]
    fn pin_calls_deserialize_optional_fields() {
        let rename: Rename = serde_json::from_value(json!({ "id": 4, "name": null })).unwrap();
        assert_eq!(rename.id, 4);
        assert_eq!(rename.name, None);

        let new_folder: NewFolder =
            serde_json::from_value(json!({ "space": 2, "parent": 9, "index": null })).unwrap();
        assert_eq!(
            (new_folder.space, new_folder.parent, new_folder.index),
            (2, Some(9), None)
        );

        let side: Back = serde_json::from_value(json!({ "id": 8, "side": 1 })).unwrap();
        assert_eq!((side.id, side.side), (8, 1));

        let set_open: SetOpen = serde_json::from_value(json!({ "id": 3, "open": true })).unwrap();
        assert_eq!((set_open.id, set_open.open), (3, true));
    }
}
