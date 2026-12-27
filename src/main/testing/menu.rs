// Text inspection and label lookup over native `MenuItem` lists so e2e runs
// can verify and invoke context menus without opening OS popups.

use wren::MenuItem;

/// Formats `items` on one line: labels separated by commas, separators as
/// " | ", disabled items in brackets, and submenus followed by ">".
pub fn menu_text(items: &[MenuItem]) -> String {
    let mut sections = vec![Vec::new()];
    for item in items {
        let label = match item {
            MenuItem::Separator => {
                sections.push(Vec::new());
                continue;
            }
            MenuItem::Item {
                label,
                enabled: true,
                ..
            } => label.clone(),
            MenuItem::Item { label, .. } => format!("[{label}]"),
            MenuItem::Submenu { label, .. } => format!("{} >", label.as_deref().unwrap_or("")),
            _ => continue,
        };
        if let Some(section) = sections.last_mut() {
            section.push(label);
        }
    }
    let sections: Vec<String> = sections
        .into_iter()
        .filter(|section| !section.is_empty())
        .map(|section| section.join(", "))
        .collect();
    sections.join(" | ")
}

/// Returns the ID of the first enabled item labelled `wanted` in `items` or
/// any nested submenu.
pub fn item_labelled(items: &[MenuItem], wanted: &str) -> Option<String> {
    items.iter().find_map(|item| match item {
        MenuItem::Item {
            id,
            label,
            enabled: true,
            ..
        } if label == wanted => Some(id.clone()),
        MenuItem::Submenu { items, .. } => item_labelled(items, wanted),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_text_drops_empty_sections_around_separators() {
        assert_eq!(menu_text(&[]), "");
        assert_eq!(menu_text(&[MenuItem::Separator]), "");
        assert_eq!(
            menu_text(&[
                MenuItem::Separator,
                MenuItem::item("open", "Open"),
                MenuItem::Item {
                    id: "close".into(),
                    label: "Close".into(),
                    enabled: false,
                    checked: false,
                },
                MenuItem::Separator,
                MenuItem::Separator,
                MenuItem::submenu("More", vec![MenuItem::item("nested", "Nested")]),
                MenuItem::Separator,
            ]),
            "Open, [Close] | More >"
        );
    }

    #[test]
    fn item_labelled_finds_first_enabled_item_including_submenus() {
        let items = vec![
            MenuItem::Item {
                id: "disabled".into(),
                label: "Copy".into(),
                enabled: false,
                checked: false,
            },
            MenuItem::submenu("More", vec![MenuItem::item("enabled-copy", "Copy")]),
        ];
        assert_eq!(
            item_labelled(&items, "Copy").as_deref(),
            Some("enabled-copy")
        );
        assert_eq!(item_labelled(&items, "Missing"), None);
    }
}
