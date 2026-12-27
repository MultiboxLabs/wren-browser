// The active tab's site, as the page info popover shows it, with its menus and
// buttons. page_info.rs does what they ask.

use serde::Serialize;
use ts_rs::TS;
use wren::unstable_ui::UIText;
use wren::{Browser, Error, MainThread, PermissionSetting, SiteAction, SiteSecurity, WebView};

use super::contract::{contract, on, on_later, send};
use super::{WindowRef, log_unshown, with_browser};
use crate::features::page_info;
use crate::features::windows::BrowserWindow;
use crate::menus;

contract! {
    /// Null before the active tab has shown a page.
    call GetState = "site.state" {} -> Option<Site>;
    event StateChanged = "site.state" (Option<Site>);
    /// A permission's menu at a point in the page; the app sets what is
    /// chosen, then answers with it.
    call PermissionMenu = "site.permissionMenu" { id: String, x: f64, y: f64 } -> Option<String>;
    /// The site's other settings (Chromium's pages and dialogs for it), as
    /// `permissionMenu`.
    call Menu = "site.menu" { x: f64, y: f64 } -> Option<String>;
    /// Chromium's certificate viewer, for a connection with one.
    call Certificate = "site.certificate" {} -> ();
    /// Reloads the page, for the changes made to apply.
    call Reload = "site.reload" {} -> ();
}

/// The active tab's site, as the page info popover shows it.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Site {
    /// "https://example.com", or "" for a page with no origin of its own.
    origin: String,
    security: Security,
    /// Chrome's summary of it: "Connection is secure".
    summary: String,
    /// The connection has a certificate, which `site.certificate` shows.
    has_certificate: bool,
    /// A change made here applies once the page reloads.
    reload_needed: bool,
    permissions: Vec<Permission>,
}

/// How the active tab's connection stands, as Chromium judges it.
#[derive(Serialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(rename = "SiteSecurity")]
pub enum Security {
    Secure,
    NotSecure,
    Dangerous,
    Internal,
    Enterprise,
}

/// A permission or setting Chrome's page info lists for the site: those set
/// for it, in use, or changed here.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "SitePermission")]
pub struct Permission {
    /// Chromium's name for it: "geolocation", "notifications".
    id: String,
    /// In Chromium's language: "Location", and "Allowed" or "Using now".
    label: String,
    state: String,
    /// Allowed, by the site's setting or by the default.
    allowed: bool,
    /// Set by policy or an extension: the user cannot change it.
    managed: bool,
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    on(web_view, window, |page, _: GetState| {
        with_browser(page, |_, browser| Ok(site(browser)))
    });

    on_later(web_view, window, move |page, at: PermissionMenu, answer| {
        log_unshown(with_browser(page, |window, browser| {
            let site = browser.site().map_err(|error| error.to_string())?;
            let permission = site
                .permissions
                .iter()
                .find(|permission| permission.id == at.id)
                .ok_or_else(|| Error::InvalidArgument.to_string())?;
            let items = menus::permission_menu_items(permission);
            let browser = browser.clone();
            let done = move |chosen: Option<String>| {
                if let Some(chosen) = &chosen {
                    page_info::choose_permission(&browser, site.state.page, &at.id, chosen);
                }
                answer.give(Ok(chosen));
            };
            super::show_menu(
                &*page.state()?,
                mt,
                window,
                (at.x, at.y),
                &items,
                None,
                done,
            )
        }));
    });

    on_later(web_view, window, move |page, at: Menu, answer| {
        log_unshown(with_browser(page, |window, browser| {
            let site = browser.site().ok().map(|site| site.state);
            let web = site.is_some_and(|site| site.security != SiteSecurity::Internal);
            let items = menus::site_menu_items(web);
            let browser = browser.clone();
            let done = move |chosen: Option<String>| {
                if let (Some(chosen), Some(site)) = (&chosen, site) {
                    page_info::choose(&browser, site.page, chosen);
                }
                answer.give(Ok(chosen));
            };
            super::show_menu(
                &*page.state()?,
                mt,
                window,
                (at.x, at.y),
                &items,
                None,
                done,
            )
        }));
    });

    on(web_view, window, |page, _: Certificate| {
        with_browser(page, |_, browser| {
            page_info::act(browser, SiteAction::Certificate)
        })
    });

    on(web_view, window, |page, _: Reload| {
        with_browser(page, |_, browser| {
            page_info::act(browser, SiteAction::Reload)
        })
    });
}

/// Tells the page the active tab's site changed: another page, its
/// security, or its permissions.
pub fn send_site(window: &BrowserWindow, browser: &Browser) {
    send::<StateChanged>(&window.page.web_view, &site(browser));
}

/// Tells the page there is no site: its space has no Browser.
pub fn send_no_site(window: &BrowserWindow) {
    send::<StateChanged>(&window.page.web_view, &None);
}

fn site(browser: &Browser) -> Option<Site> {
    let info = browser.site().ok()?;
    let permissions = info
        .permissions
        .into_iter()
        .enumerate()
        .map(|(index, permission)| {
            let setting = match permission.setting {
                PermissionSetting::Default => permission.default_setting,
                setting => setting,
            };
            Permission {
                id: permission.id,
                label: browser.site_permission_text(index, UIText::Label),
                state: browser.site_permission_text(index, UIText::State),
                allowed: setting == PermissionSetting::Allow,
                managed: permission.managed,
            }
        })
        .collect();
    Some(Site {
        origin: info.origin,
        security: match info.state.security {
            SiteSecurity::Secure => Security::Secure,
            SiteSecurity::NotSecure => Security::NotSecure,
            SiteSecurity::Dangerous => Security::Dangerous,
            SiteSecurity::Internal => Security::Internal,
            SiteSecurity::Enterprise => Security::Enterprise,
        },
        summary: browser.site_text(UIText::Title),
        has_certificate: info.state.has_certificate,
        reload_needed: info.state.reload_needed,
        permissions,
    })
}
