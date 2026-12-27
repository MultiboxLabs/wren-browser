// What the app does to a tab group: collapsing and renaming it, its
// colours, and its name where a menu lists it. The Colour menu
// itself is built with the rest of a group's menu (menus/item.rs).

use serde::Serialize;
use ts_rs::TS;
use wren::{Browser, BrowserTab, Error, MainThread, TabGroup, TabGroupColor};

use crate::app::{State, strings};
use crate::features::analytics::{Event, TabFrom};

/// Gives a group the colour at `at` in `COLORS`, which the Colour menu names
/// it by; any other text changes nothing.
pub fn set_color(group: TabGroup, at: &str) -> Result<(), Error> {
    let Some(&color) = at.parse().ok().and_then(|at: usize| COLORS.get(at)) else {
        return Ok(());
    };
    let info = group.info()?;
    group.set_visuals(&info.title, color, info.collapsed)
}

/// Collapses an open group, or opens a collapsed one.
pub fn toggle(group: TabGroup) -> Result<(), Error> {
    let info = group.info()?;
    group.set_visuals(&info.title, info.color, !info.collapsed)
}

/// Gives a group `title` as its name, without the spaces round it.
pub fn rename(group: TabGroup, title: &str) -> Result<(), Error> {
    let info = group.info()?;
    group.set_visuals(title.trim(), info.color, info.collapsed)
}

/// The colours a group may have, in the order its Colour menu lists them.
pub const COLORS: [TabGroupColor; 9] = [
    TabGroupColor::Grey,
    TabGroupColor::Blue,
    TabGroupColor::Red,
    TabGroupColor::Yellow,
    TabGroupColor::Green,
    TabGroupColor::Pink,
    TabGroupColor::Purple,
    TabGroupColor::Cyan,
    TabGroupColor::Orange,
];

/// The colour fewest of `used` have, the first of the menu's on a tie: what a
/// new group takes, so that groups next to each other are told apart.
pub fn least_used_color(used: &[TabGroupColor]) -> TabGroupColor {
    COLORS
        .into_iter()
        .min_by_key(|color| used.iter().filter(|used| *used == color).count())
        .unwrap_or(TabGroupColor::Grey)
}

/// One of Chromium's group colours, as the page has a colour for each.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum GroupColor {
    Grey,
    Blue,
    Red,
    Yellow,
    Green,
    Pink,
    Purple,
    Cyan,
    Orange,
}

impl From<TabGroupColor> for GroupColor {
    fn from(color: TabGroupColor) -> GroupColor {
        match color {
            TabGroupColor::Grey => GroupColor::Grey,
            TabGroupColor::Blue => GroupColor::Blue,
            TabGroupColor::Red => GroupColor::Red,
            TabGroupColor::Yellow => GroupColor::Yellow,
            TabGroupColor::Green => GroupColor::Green,
            TabGroupColor::Pink => GroupColor::Pink,
            TabGroupColor::Purple => GroupColor::Purple,
            TabGroupColor::Cyan => GroupColor::Cyan,
            TabGroupColor::Orange => GroupColor::Orange,
        }
    }
}

/// A group colour's name, as a menu shows it.
pub fn color_label(color: TabGroupColor) -> &'static str {
    match color {
        TabGroupColor::Grey => strings::menus::tab_groups::GREY,
        TabGroupColor::Blue => strings::menus::tab_groups::BLUE,
        TabGroupColor::Red => strings::menus::tab_groups::RED,
        TabGroupColor::Yellow => strings::menus::tab_groups::YELLOW,
        TabGroupColor::Green => strings::menus::tab_groups::GREEN,
        TabGroupColor::Pink => strings::menus::tab_groups::PINK,
        TabGroupColor::Purple => strings::menus::tab_groups::PURPLE,
        TabGroupColor::Cyan => strings::menus::tab_groups::CYAN,
        TabGroupColor::Orange => strings::menus::tab_groups::ORANGE,
    }
}

/// A group's title, or its colour for an untitled one.
pub fn name(group: TabGroup) -> String {
    match group.info() {
        Ok(info) if !info.title.is_empty() => info.title,
        Ok(info) => strings::menus::tab_groups::untitled(color_label(info.color)),
        Err(_) => strings::menus::tab_groups::untitled(color_label(TabGroupColor::Grey)),
    }
}

/// Puts `tabs` in a new group, which is named "Group 1", "Group 2" and so on
/// and takes the colour the Browser's groups use least, so it is never left
/// untitled and grey.
pub fn new_group(
    mt: MainThread,
    browser: &Browser,
    tabs: &[BrowserTab],
) -> Result<TabGroup, Error> {
    let groups = browser.tabs().map(|tabs| tabs.groups).unwrap_or_default();
    let used: Vec<_> = groups.iter().map(|group| group.color).collect();
    let titles: Vec<_> = groups.into_iter().map(|group| group.title).collect();
    let number = next_group_number(&titles);
    let group = BrowserTab::group(mt, tabs)?;
    group.set_visuals(
        &strings::sidebar::groups::numbered(number),
        least_used_color(&used),
        false,
    )?;
    Ok(group)
}

/// All tab groups in `browser`, in their order.
#[expect(dead_code, reason = "wired by menus/item.rs in Stage 8")]
pub fn all(browser: &Browser) -> Vec<TabGroup> {
    browser
        .tabs()
        .map(|tabs| tabs.groups.into_iter().map(|group| group.id).collect())
        .unwrap_or_default()
}

/// Adds `tabs` to `group`.
pub fn add(group: TabGroup, tabs: &[BrowserTab]) -> Result<(), Error> {
    group.add(tabs)
}

/// Opens a new blank tab at the end of `group`, keeping it in `group` and
/// placing it in a row of its own.
pub fn new_tab(
    state: &State,
    mt: MainThread,
    browser: &Browser,
    group: TabGroup,
    from: TabFrom,
) -> Result<(), Error> {
    let listed = super::listed(state, browser);
    let members = in_group(browser, group);
    let index = members
        .last()
        .and_then(|last| listed.iter().position(|tab| tab == last))
        .map_or(0, |at| at + 1);
    let place = super::NewPlace {
        index,
        group: Some(group),
        beside: None,
    };
    super::open_new(state, mt, browser, "", place, true)?;
    state.analytics.record(Event::TabOpened { from });
    Ok(())
}

/// Removes `tabs` from whatever tab group they belong to.
pub fn ungroup(mt: MainThread, tabs: &[BrowserTab]) -> Result<(), Error> {
    BrowserTab::ungroup(mt, tabs)
}

/// The group an ID from a page names, if it is `browser`'s.
pub fn group(mt: MainThread, browser: &Browser, id: &str) -> Option<TabGroup> {
    TabGroup::parse(mt, id).filter(|group| group.browser().as_ref() == Some(browser))
}

/// The tabs of `group`, in their order.
pub fn in_group(browser: &Browser, group: TabGroup) -> Vec<BrowserTab> {
    super::all(browser)
        .into_iter()
        .filter(|tab| tab.state().is_ok_and(|state| state.group == Some(group)))
        .collect()
}

fn next_group_number(titles: &[String]) -> usize {
    (1..)
        .find(|number| !titles.contains(&strings::sidebar::groups::numbered(number)))
        .unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn next_group_number_picks_lowest_unused_positive_number() {
        assert_eq!(next_group_number(&[]), 1);
        assert_eq!(next_group_number(&["Work".into()]), 1);
        let one = strings::sidebar::groups::numbered(1);
        let three = strings::sidebar::groups::numbered(3);
        assert_eq!(next_group_number(std::slice::from_ref(&one)), 2);
        assert_eq!(next_group_number(&[one, three]), 2);
    }

    #[test]
    fn least_used_color_picks_first_minimum_in_menu_order() {
        assert_eq!(least_used_color(&[]), TabGroupColor::Grey);
        assert_eq!(
            least_used_color(&[TabGroupColor::Grey]),
            TabGroupColor::Blue
        );
        // When all 9 colours appear once, ties break back to the first (Grey).
        assert_eq!(least_used_color(&COLORS), TabGroupColor::Grey);
        // Everything used once except Cyan (used zero times).
        let used: Vec<_> = COLORS
            .into_iter()
            .filter(|c| *c != TabGroupColor::Cyan)
            .collect();
        assert_eq!(least_used_color(&used), TabGroupColor::Cyan);
    }

    #[test]
    fn every_group_color_has_a_label_of_its_own() {
        let labels: HashSet<_> = COLORS.into_iter().map(color_label).collect();
        assert_eq!(labels.len(), COLORS.len());
        assert!(!labels.contains(""));
    }
}
