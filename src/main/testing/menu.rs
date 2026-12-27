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
    let sections: Vec<String> = sections.iter().map(|section| section.join(", ")).collect();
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
