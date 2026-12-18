// Whether a move takes tabs to another profile, where they are made again
// without their history (windows/move_tabs.rs), and what of them: tabs of
// the list a drop moves, or a Mini Wren's page. The page asks before they go,
// unless the user said not to (ipc/profile_move.rs).

use serde::Serialize;
use wren::{Browser, MainThread};

use super::{Destination, ItemRef, Listed, listed, moving, place_of};
use crate::app::State;
use crate::db::SpaceId;
use crate::windows::{self, Place, WindowId};

/// What a move makes again in another profile, tabs of the list or a Mini
/// Wren's page, as the page asks about it.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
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
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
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
