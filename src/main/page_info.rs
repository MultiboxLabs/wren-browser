// Page info: what the popover's menus and buttons do to the active tab's site.
// Chromium has the site and its settings, and the page draws them
// (ipc/site.rs). menus/site.rs lists the menus.

use wren::{Browser, PageToken, SiteAction};

use crate::menus::site as menu;

/// Sets permission `id` of `page`, as `chosen` from its menu says. `page` is
/// the one the menu is about: a choice made once the tab shows another does
/// nothing.
pub fn choose_permission(browser: &Browser, page: PageToken, id: &str, chosen: &str) {
    if let Some(setting) = menu::chosen_setting(chosen)
        && let Err(error) = browser.set_site_permission(page, id, setting)
    {
        eprintln!("Wren set no permission {id}: {error:?}");
    }
}

/// Opens what `chosen` from the site's menu names, for `page`, the one the
/// menu is about.
pub fn choose(browser: &Browser, page: PageToken, chosen: &str) {
    if let Some(action) = menu::chosen_action(chosen) {
        let _ = browser.site_action(page, action);
    }
}

/// Acts on the active tab's page as it is now.
pub fn act(browser: &Browser, action: SiteAction) -> Result<(), String> {
    let site = browser.site().map_err(failed)?;
    browser.site_action(site.state.page, action).map_err(failed)
}

fn failed(error: wren::Error) -> String {
    format!("{error:?}")
}
