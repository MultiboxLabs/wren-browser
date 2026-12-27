// The user's spaces: listing, making, changing, ordering and deleting them,
// each done by spaces.rs, and the menu of one. The Library and the sidebar's
// space switcher show them.

use wren::{MainThread, WebView};

use super::contract::{contract, on, on_later};
use super::{WindowRef, broadcast, with_window};
use crate::app::State;
use crate::db::{NewSpace, SpaceChange, SpaceId, SpaceRow};
use crate::menus::{self, SpaceMenuChoice};
use crate::spaces;

contract! {
    /// Every space, of any profile, in the user's order.
    call List = "spaces.list" {} -> Vec<SpaceRow>;
    /// Adds one after every other, and answers with it.
    call Create = "spaces.create" { profile: String, space: NewSpace } -> SpaceRow;
    /// Changes what is given, and answers with the space as it is now.
    call Update = "spaces.update" { id: SpaceId, change: SpaceChange } -> SpaceRow;
    /// Moves one to `index` among every space; past the last puts it last.
    call Move = "spaces.move" { id: SpaceId, index: usize } -> ();
    /// Fails for the app's last space, and when a page's "Leave site?" keeps
    /// it; a profile can be left with none.
    call Delete = "spaces.delete" { id: SpaceId } -> ();
    /// Shows a space's context menu at a point in the page; answers with what
    /// is chosen, for the page to do.
    call Menu = "spaces.menu" { x: f64, y: f64 } -> Option<SpaceMenuChoice>;
    /// The spaces changed, here or in another window: read them again.
    event Changed = "spaces.changed" (());
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    on(web_view, window, |page, _: List| {
        page.state()?.db.list_spaces()
    });

    on(web_view, window, move |page, create: Create| {
        spaces::create(&*page.state()?, mt, &create.profile, create.space)
    });

    on(web_view, window, |page, update: Update| {
        spaces::update(&*page.state()?, update.id, update.change)
    });

    on(web_view, window, |page, moved: Move| {
        spaces::reorder(&*page.state()?, moved.id, moved.index)
    });

    // Its Browsers close with their tabs first; then the windows on it move to
    // another of the profile's, or with none left, to the space used last.
    on_later(web_view, window, |page, of: Delete, answer| {
        match page.state() {
            Ok(state) => spaces::delete(&state, of.id, move |deleted| answer.give(deleted)),
            Err(error) => answer.give(Err(error.into())),
        }
    });

    // It needs no Browser, as a space may have none. A menu that is not shown
    // drops the answer, which fails the call.
    on_later(web_view, window, move |page, at: Menu, answer| {
        let shown = with_window(page, |window| {
            let items = menus::space_menu_items();
            let done = move |chosen: Option<String>| {
                answer.give(Ok(chosen.as_deref().and_then(menus::space_menu_choice)));
            };
            super::show_menu(
                &*page.state()?,
                mt,
                window,
                (at.x, at.y),
                &items,
                None,
                done,
            )
        });
        if let Err(error) = shown {
            eprintln!("Wren showed no menu: {error}");
        }
    });
}

/// Tells every window's page that the spaces changed, to read them again.
pub fn broadcast_spaces(state: &State) {
    broadcast::<Changed>(state, &());
}
