// What the app does to a tab group: collapsing and renaming it, its
// colours, and its name where a menu lists it. The Colour menu
// itself is built with the rest of a group's menu (menus/item.rs).

use serde::Serialize;
use wren::{Error, TabGroup, TabGroupColor};

use crate::app::strings;

/// Gives a group the colour of a name (`color_name`); an unknown name
/// changes nothing.
pub fn set_color(group: TabGroup, name: &str) -> Result<(), Error> {
    let Some(&color) = COLORS.iter().find(|&&color| color_name(color) == name) else {
        return Ok(());
    };
    let (_, collapsed) = group.visuals()?;
    group.set_visuals(&group.title(), color, collapsed)
}

/// Collapses an open group, or opens a collapsed one.
pub fn toggle(group: TabGroup) -> Result<(), Error> {
    let (color, collapsed) = group.visuals()?;
    group.set_visuals(&group.title(), color, !collapsed)
}

/// Gives a group `title` as its name, without the spaces round it.
pub fn rename(group: TabGroup, title: &str) -> Result<(), Error> {
    let (color, collapsed) = group.visuals()?;
    group.set_visuals(title.trim(), color, collapsed)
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

/// One of Chromium's group colours, as the page draws it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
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

/// A group colour's name, for the page, which has a colour for each.
pub fn color_name(color: TabGroupColor) -> &'static str {
    match color {
        TabGroupColor::Grey => "grey",
        TabGroupColor::Blue => "blue",
        TabGroupColor::Red => "red",
        TabGroupColor::Yellow => "yellow",
        TabGroupColor::Green => "green",
        TabGroupColor::Pink => "pink",
        TabGroupColor::Purple => "purple",
        TabGroupColor::Cyan => "cyan",
        TabGroupColor::Orange => "orange",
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
    match group.title() {
        title if !title.is_empty() => title,
        _ => {
            let color = group
                .visuals()
                .map_or(TabGroupColor::Grey, |(color, _)| color);
            strings::menus::tab_groups::untitled(color_label(color))
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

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
    fn every_group_color_has_unique_name_and_non_empty_label() {
        let names: HashSet<_> = COLORS.into_iter().map(color_name).collect();
        assert_eq!(names.len(), COLORS.len());
        for color in COLORS {
            assert!(!color_label(color).is_empty());
        }
    }
}
