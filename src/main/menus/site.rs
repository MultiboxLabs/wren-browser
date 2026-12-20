// The page info popover's menus: a permission's settings, and the site's
// other settings. What is chosen is done by ipc/site.rs, as page info is
// Chromium's.

use wren::{MenuItem, PermissionSetting, SiteAction, SitePermission};

use super::enabled;
use crate::app::strings;

pub const SETTINGS: &str = "settings";
const DATA: &str = "data";

/// Items for a site permission's menu.
pub fn permission_menu_items(permission: &SitePermission) -> Vec<MenuItem> {
    let choice = |setting: PermissionSetting, label: String| MenuItem::Item {
        id: setting_name(setting).into(),
        label,
        enabled: !permission.managed,
        checked: permission.setting == setting,
    };
    let mut items = vec![choice(
        PermissionSetting::Default,
        strings::menus::site::default(setting_label(permission.default_setting)),
    )];
    items.extend(
        [PermissionSetting::Allow, PermissionSetting::Block]
            .into_iter()
            .filter(|&setting| setting != permission.default_setting)
            .map(|setting| choice(setting, setting_label(setting).into())),
    );
    items
}

/// The setting an item of a permission's menu stands for.
pub fn chosen_setting(chosen: &str) -> Option<PermissionSetting> {
    [
        PermissionSetting::Default,
        PermissionSetting::Allow,
        PermissionSetting::Block,
    ]
    .into_iter()
    .find(|&setting| chosen == setting_name(setting))
}

/// Items for a site's other settings menu.
pub fn site_menu_items(web: bool) -> Vec<MenuItem> {
    vec![
        enabled(
            MenuItem::item(SETTINGS, strings::menus::site::SITE_SETTINGS),
            web,
        ),
        enabled(
            MenuItem::item(DATA, strings::menus::site::COOKIES_AND_SITE_DATA),
            web,
        ),
    ]
}

/// What an item of the site's menu opens.
pub fn chosen_action(chosen: &str) -> Option<SiteAction> {
    match chosen {
        SETTINGS => Some(SiteAction::Settings),
        DATA => Some(SiteAction::Data),
        _ => None,
    }
}

fn setting_name(setting: PermissionSetting) -> &'static str {
    match setting {
        PermissionSetting::Default => "default",
        PermissionSetting::Ask => "ask",
        PermissionSetting::Allow => "allow",
        PermissionSetting::Block => "block",
    }
}

fn setting_label(setting: PermissionSetting) -> &'static str {
    match setting {
        PermissionSetting::Allow => strings::menus::site::ALLOW,
        PermissionSetting::Block => strings::menus::site::BLOCK,
        PermissionSetting::Ask | PermissionSetting::Default => strings::menus::site::ASK,
    }
}
