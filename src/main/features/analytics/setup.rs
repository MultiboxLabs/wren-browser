// How Wren is set up, as the usage report carries it: the settings a person
// chooses among, and roughly how many spaces, pins and tabs they keep. It is
// read each minute Wren is in front (analytics/mod.rs), as the Browsers have
// closed by the time Wren hears of a quit.

use serde::Serialize;
use serde_json::{Map, Value};
use wren::{DefaultBrowser, MainThread};

use crate::app::State;
use crate::db::{AddressBar, ArchiveAfter, LayoutMode, LinksFromApps, UnloadAfter};
use crate::features::{clipboard, settings, sidebar, tabs};

/// Only settings' own values and rough numbers: what the user named or
/// opened is never among them.
#[derive(Serialize)]
struct Setup {
    layout_mode: LayoutMode,
    address_bar: AddressBar,
    #[serde(skip_serializing_if = "Option::is_none")]
    sidebar_docked: Option<bool>,
    archive_after: ArchiveAfter,
    unload_after: UnloadAfter,
    links_from_apps: LinksFromApps,
    auto_picture_in_picture: bool,
    automatic_updates: bool,
    beta_updates: bool,
    block_ads_in_new_profiles: bool,
    password_manager: bool,
    /// None until the system has said.
    #[serde(skip_serializing_if = "Option::is_none")]
    default_browser: Option<bool>,
    spaces: Bucket,
    profiles: Bucket,
    favorites: Bucket,
    space_pins: Bucket,
    open_tabs: Bucket,
}

/// Roughly how many, so no install stands out by its numbers.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
enum Bucket {
    #[serde(rename = "0")]
    None,
    #[serde(rename = "1")]
    One,
    #[serde(rename = "2-5")]
    Few,
    #[serde(rename = "6-20")]
    Some,
    #[serde(rename = "21+")]
    Many,
}

impl Bucket {
    fn of(count: usize) -> Bucket {
        match count {
            0 => Bucket::None,
            1 => Bucket::One,
            2..=5 => Bucket::Few,
            6..=20 => Bucket::Some,
            _ => Bucket::Many,
        }
    }
}

/// The setup now, as properties of the report's event.
pub fn read(state: &State, mt: MainThread) -> Result<Map<String, Value>, String> {
    let chosen = state.db.settings()?;
    let pins = state.db.pin_totals()?;
    let setup = Setup {
        layout_mode: chosen.layout_mode,
        address_bar: chosen.address_bar,
        sidebar_docked: sidebar::load_state(state).map(|saved| saved.is_docked()),
        archive_after: chosen.archive_after,
        unload_after: chosen.unload_after,
        links_from_apps: chosen.links_from_apps,
        auto_picture_in_picture: chosen.auto_picture_in_picture,
        automatic_updates: chosen.automatic_updates,
        beta_updates: chosen.beta_updates,
        block_ads_in_new_profiles: chosen.block_ads_in_new_profiles,
        password_manager: chosen.password_manager,
        default_browser: settings::default_browser(state)
            .and_then(|default| is_default(default.state)),
        spaces: Bucket::of(state.db.list_spaces()?.len()),
        profiles: Bucket::of(mt.profile_list().len()),
        favorites: Bucket::of(pins.favorites),
        space_pins: Bucket::of(pins.in_spaces),
        open_tabs: Bucket::of(open_tabs(state)),
    };
    match serde_json::to_value(setup) {
        Ok(Value::Object(properties)) => Ok(properties),
        Ok(_) => unreachable!("a setup is a struct"),
        Err(error) => Err(error.to_string()),
    }
}

fn is_default(state: DefaultBrowser) -> Option<bool> {
    match state {
        DefaultBrowser::Yes => Some(true),
        DefaultBrowser::No => Some(false),
        DefaultBrowser::Unknown => None,
    }
}

// The tabs the sidebars list. Incognito ones are nobody's business.
fn open_tabs(state: &State) -> usize {
    state
        .windows
        .all()
        .iter()
        .filter(|window| !window.is_mini_wren())
        .flat_map(|window| window.browsers())
        .filter(|browser| !clipboard::is_off_the_record(browser))
        .map(|browser| tabs::listed(state, &browser).len())
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_rough() {
        let named = |count| serde_json::to_value(Bucket::of(count)).unwrap();
        for (count, name) in [
            (0, "0"),
            (1, "1"),
            (2, "2-5"),
            (5, "2-5"),
            (6, "6-20"),
            (20, "6-20"),
            (21, "21+"),
            (900, "21+"),
        ] {
            assert_eq!(named(count), name);
        }
    }
}
