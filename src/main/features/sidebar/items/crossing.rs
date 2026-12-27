// Whether a move takes tabs to another profile, where they are made again
// without their history (windows/move_tabs.rs), and what of them: tabs of
// the list a drop moves (`ask_and_move`), or a Mini Wren's page opened as a tab
// (windows/mini_wren/as_tab.rs).
//
// The page of the window it happens in asks before they go
// (ipc/profile_move.rs), and the move waits for its answer, unless the user
// said not to ask, which Settings' Ask Before Moving Tabs turns back on.

use std::cell::RefCell;
use std::collections::HashMap;

use serde::Serialize;
use ts_rs::TS;
use wren::{Browser, MainThread};

use super::{Destination, ItemRef, Listed, listed, moving, place_of};
use crate::app::State;
use crate::db::SpaceId;
use crate::features::tabs::input;
use crate::features::windows::{self, Place, WindowId};
use crate::ipc;

/// A move waiting for the page's answer: it goes if the answer is yes.
type Waiting = Box<dyn FnOnce(bool)>;

/// The move each window's page is asking about.
#[derive(Default)]
pub(crate) struct Asking(RefCell<HashMap<WindowId, Waiting>>);

/// What a move makes again in another profile, tabs of the list or a Mini
/// Wren's page, as the page asks about it.
#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "MoveQuestion")]
pub struct Crossing {
    /// The space they go to; none for a window on a profile.
    space: Option<SpaceId>,
    /// The profile they go to.
    profile: String,
    /// What goes, for the page to name it.
    what: Crossed,
    /// How many tabs go, a split's two counted.
    tabs: usize,
}

/// What a move makes again in another profile.
#[derive(Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "MoveSubject")]
enum Crossed {
    /// A tab alone.
    Tab,
    /// A group, with its tabs.
    Group,
    /// Several tabs: a split's two, or several marked.
    Tabs,
}

/// What of `items` a move to `to` in window `window` makes again in another
/// profile, if any of it. A pin is never made again, as the pin itself goes
/// there, unopened (pins/), and an item that has gone is left to the move,
/// which says so.
pub fn crossing(
    state: &State,
    mt: MainThread,
    window: WindowId,
    items: &[ItemRef],
    to: &Destination,
) -> Result<Option<Crossing>, String> {
    let place = place_of(state, window, to.space)?;
    let (mut rows, mut groups, mut tabs) = (0, 0, 0);
    for item in items {
        let Ok((item, source)) = listed(mt, item) else {
            continue;
        };
        if !windows::remakes_for(state, &source, &place)? {
            continue;
        }
        rows += 1;
        groups += usize::from(matches!(item, Listed::Group(_)));
        tabs += moving(&source, item)?.len();
    }
    let Some(what) = crossed_kind(rows, groups, tabs) else {
        return Ok(None);
    };
    crossing_to(state, &place, what, tabs).map(Some)
}

fn crossed_kind(rows: usize, groups: usize, tabs: usize) -> Option<Crossed> {
    if rows == 0 {
        return None;
    }
    Some(match (rows, groups, tabs) {
        (1, 1, _) => Crossed::Group,
        (_, _, 1) => Crossed::Tab,
        _ => Crossed::Tabs,
    })
}

/// What a Mini Wren's page, a tab of `source`, makes again in another profile
/// as it goes to `place`, if it does.
pub fn page_crossing(
    state: &State,
    source: &Browser,
    place: &Place,
) -> Result<Option<Crossing>, String> {
    if !windows::remakes_for(state, source, place)? {
        return Ok(None);
    }
    crossing_to(state, place, Crossed::Tab, 1).map(Some)
}

// `what`, of `tabs` tabs, that goes to `place`.
fn crossing_to(
    state: &State,
    place: &Place,
    what: Crossed,
    tabs: usize,
) -> Result<Crossing, String> {
    let shown = windows::profile_shown(state, place)?;
    Ok(Crossing {
        space: place.space(),
        profile: shown.profile().unwrap_or_default().to_owned(),
        what,
        tabs,
    })
}

/// Calls `answered` with whether a move that makes `crossing` again in
/// another profile goes: at once if it makes nothing, or the user said not
/// to ask, or else once window `id`'s page has its answer. A page asks one
/// at a time: a move while it asks does not go.
pub fn ask_before_crossing(
    state: &State,
    id: WindowId,
    crossing: Option<Crossing>,
    answered: impl FnOnce(bool) + 'static,
) {
    let asks = state
        .db
        .settings()
        .is_ok_and(|settings| settings.ask_before_profile_move);
    let Some(crossing) = crossing.filter(|_| asks) else {
        return answered(true);
    };
    let Some(window) = state.windows.get(id) else {
        return answered(false);
    };
    let asking = &state.sidebar.asking.0;
    if asking.borrow().contains_key(&id) {
        return answered(false);
    }
    asking.borrow_mut().insert(id, Box::new(answered));
    // The dialog takes the keyboard, for Return and Escape.
    let _ = window.page.web_view.focus();
    ipc::send_profile_move_question(&window, &crossing);
}

/// Gives the move window `id`'s page asks about the user's answer, and the
/// tab in front the keyboard back. Fails if it asks nothing.
pub fn answer_crossing(state: &State, id: WindowId, go: bool) -> Result<(), String> {
    let window = state.windows.get(id).ok_or("The window is closing.")?;
    if !answer(state, id, go) {
        return Err("The window asks nothing.".into());
    }
    if let Some(browser) = window.browser() {
        input::give_back_keyboard(state, &browser);
    }
    Ok(())
}

/// Forgets the move window `id`'s page asks about, as the window closes: no
/// answer can come, and the move does not go.
pub fn forget_crossing(state: &State, id: WindowId) {
    answer(state, id, false);
}

// Gives window `id`'s move the answer, and says whether one was asked.
fn answer(state: &State, id: WindowId, go: bool) -> bool {
    let answered = state.sidebar.asking.0.borrow_mut().remove(&id);
    answered.map(|answered| answered(go)).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn crossed_kind_distinguishes_none_single_tab_group_and_multiple_tabs() {
        assert_eq!(crossed_kind(0, 0, 0), None);
        assert_eq!(crossed_kind(1, 0, 1), Some(Crossed::Tab));
        // A single split row carries 2 tabs -> Tabs.
        assert_eq!(crossed_kind(1, 0, 2), Some(Crossed::Tabs));
        // A single group row is always Group regardless of tab count.
        assert_eq!(crossed_kind(1, 1, 1), Some(Crossed::Group));
        assert_eq!(crossed_kind(1, 1, 5), Some(Crossed::Group));
        // Multiple marked rows -> Tabs.
        assert_eq!(crossed_kind(2, 0, 2), Some(Crossed::Tabs));
    }

    #[test]
    fn crossing_serializes_in_camel_case() {
        let crossing = Crossing {
            space: Some(4),
            profile: "work".into(),
            what: Crossed::Group,
            tabs: 3,
        };
        assert_eq!(
            serde_json::to_value(&crossing).unwrap(),
            json!({ "space": 4, "profile": "work", "what": "group", "tabs": 3 })
        );
    }
}
