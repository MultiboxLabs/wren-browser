// Page info: what the popover's menus and buttons do to the active tab's site.
// Chromium has the site and its settings, and the page draws them
// (ipc/site.rs). menus/site.rs lists the menus.

use wren::{Browser, Error, PageToken, SiteAction, SitePermission, SiteSecurity};

use crate::menus::site as menu;

/// The active tab's `PageToken` and permission `id`, for showing its menu.
pub fn permission(browser: &Browser, id: &str) -> Result<(PageToken, SitePermission), String> {
    let site = browser.site().map_err(|error| error.to_string())?;
    let permission = site
        .permissions
        .into_iter()
        .find(|permission| permission.id == id)
        .ok_or_else(|| Error::InvalidArgument.to_string())?;
    Ok((site.state.page, permission))
}

/// The active tab's `PageToken` and whether it is a web origin (as opposed to
/// an internal page), for showing the site menu.
pub fn menu_target(browser: &Browser) -> (Option<PageToken>, bool) {
    let site = browser.site().ok().map(|site| site.state);
    let web = site.is_some_and(|site| site.security != SiteSecurity::Internal);
    (site.map(|site| site.page), web)
}

/// Sets permission `id` of `page`, as `chosen` from its menu says. `page` is
/// the one the menu is about: a choice made once the tab shows another does
/// nothing.
pub fn choose_permission(browser: &Browser, page: PageToken, id: &str, chosen: &str) {
    if let Some(setting) = menu::chosen_setting(chosen)
        && let Err(error) = browser.set_site_permission(page, id, setting)
    {
        eprintln!("Wren set no permission {id}: {error}");
    }
}

/// Opens what `chosen` from the site's menu names, for `page`, the one the
/// menu is about.
pub fn choose(browser: &Browser, page: PageToken, chosen: &str) {
    if let Some(action) = menu::chosen_action(chosen)
        && let Err(error) = browser.site_action(page, action)
    {
        eprintln!("Wren could not run site action {chosen}: {error}");
    }
}

/// Acts on the active tab's page as it is now.
pub fn act(browser: &Browser, action: SiteAction) -> Result<(), String> {
    let site = browser.site().map_err(|error| error.to_string())?;
    browser
        .site_action(site.state.page, action)
        .map_err(|error| error.to_string())
}
