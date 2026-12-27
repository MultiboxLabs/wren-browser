// What the system asks the app to open: a link clicked in another app while
// Wren is the default browser, or a page opened with it, and on Windows the
// URLs and files Wren was launched with. Only web and file addresses open
// (`tabs::opens_from_outside`), as Windows passes a launch's URLs of any
// scheme. Each opens where
// Settings says: in a Mini Wren of its own (mini_wren/from_apps.rs), which
// goes back to the app that sent it as it closes, or in a new tab of the
// window the user browses in (held_tabs.rs).

use std::rc::Rc;

use wren::{MainThread, OpenURLsRequest, OpenURLsSource};

use super::held_tabs;
use super::mini_wren::HeldMiniWren;
use crate::app::State;
use crate::db::LinksFromApps;
use crate::features::{tabs, windows};
use crate::platform::RunningApp;

/// Opens `request`'s URLs where Settings says, now or once the app can: in
/// Mini Wren, going back to the app that sent them as each closes if it is
/// known, or in new tabs. Settings that can't be read open them in Mini
/// Wren, as they do by default.
pub fn open_urls(state: &Rc<State>, mt: MainThread, request: &OpenURLsRequest) {
    let urls = request
        .urls
        .iter()
        .filter(|url| tabs::opens_from_outside(url));
    let opens_in = state
        .db
        .settings()
        .map(|settings| settings.links_from_apps)
        .unwrap_or_default();
    if opens_in == LinksFromApps::Tab {
        return held_tabs::hold(state, mt, urls.cloned());
    }
    let return_to = sender(request);
    let pages = urls.map(|url| HeldMiniWren {
        url: url.clone(),
        return_to: return_to.clone(),
    });
    windows::mini_wren::hold(state, mt, pages);
}

fn sender(request: &OpenURLsRequest) -> Option<RunningApp> {
    let (id, name) = sender_named(request)?;
    RunningApp::from_sender(id, name)
}

// The app that sent the links, by its ID and its name, or its ID with
// none: only an app with an ID sends them as itself.
fn sender_named(request: &OpenURLsRequest) -> Option<(String, String)> {
    if request.source != OpenURLsSource::App {
        return None;
    }
    let id = request.app_id.clone()?;
    let name = request.app_name.clone().unwrap_or_else(|| id.clone());
    Some((id, name))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(
        source: OpenURLsSource,
        app_id: Option<&str>,
        app_name: Option<&str>,
    ) -> OpenURLsRequest {
        OpenURLsRequest {
            urls: vec!["https://example.com".into()],
            source,
            app_id: app_id.map(Into::into),
            app_name: app_name.map(Into::into),
            app_path: None,
        }
    }

    #[test]
    fn names_the_sending_app_by_its_name_or_id() {
        let named = request(
            OpenURLsSource::App,
            Some("com.example.App"),
            Some("Example"),
        );
        assert_eq!(
            sender_named(&named),
            Some(("com.example.App".into(), "Example".into()))
        );
        let unnamed = request(OpenURLsSource::App, Some("com.example.App"), None);
        assert_eq!(
            sender_named(&unnamed),
            Some(("com.example.App".into(), "com.example.App".into()))
        );
    }

    #[test]
    fn takes_the_sending_app_only_from_an_app_with_an_id() {
        assert!(sender(&request(OpenURLsSource::App, None, Some("tool"))).is_none());
        assert!(
            sender(&request(
                OpenURLsSource::Handoff,
                Some("com.example.App"),
                None
            ))
            .is_none()
        );
        assert!(
            sender(&request(
                OpenURLsSource::Unknown,
                Some("com.example.App"),
                None
            ))
            .is_none()
        );
    }
}
