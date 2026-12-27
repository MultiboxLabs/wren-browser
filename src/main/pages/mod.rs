// The renderer's pages, all on the app's scheme, and serving them.

#[cfg(debug_assertions)]
mod dev_server;
mod embedded;
pub mod icons;
mod policy;
pub mod tab_images;

#[cfg(debug_assertions)]
use std::rc::Rc;

use wren::{
    Profile, SchemeFailure, SchemeRequest, SchemeResponse, WebView, WebViewKind, WebViewOptions,
};

pub const SCHEME: &str = "wren";

/// The query a page with `glass` loads with where this Mac draws glass
/// (utils/glass.ts in the renderer). The page can't tell by its CSS: the
/// web view is made with glass on every Mac, for its Core Animation blurs,
/// so `-wren-glass` is there even where glass never draws.
const GLASS_DRAWS: &str = "?glass";

/// A page of the renderer, src/renderer/pages/<host>, shown as
/// wren://<host>/.
pub struct Page {
    pub host: &'static str,
    /// Its page may call the app (`wren.invoke`).
    pub messages: bool,
    /// Its page may show tabs and side panels (`<wren-view>`).
    pub embeds_views: bool,
    /// Its page may mark elements for Chromium's bubbles to hang off
    /// (`<embed type="application/x-wren-anchor">`).
    pub anchors: bool,
    /// A tab may load it (a typed address); otherwise only the app's own web
    /// views get it.
    pub in_tabs: bool,
    /// Its page runs in a tab and reaches the app over Wren Components' relay
    /// (`extensions/bridge.rs`). Must have `in_tabs: true` and `messages: false`.
    pub relayed: bool,
    /// Its page's `wheel` events say where a trackpad scroll is: the fingers
    /// landing, moving and lifting, and its glide after (`wrenPhase`).
    pub wheel_phases: bool,
    /// Its page may fetch the icons the app names to it (`icons::PATH`).
    pub icons: bool,
    /// Its page may draw elements as Liquid Glass (`-wren-glass`), and its
    /// `backdrop-filter` blurs draw beside the glass, with Core Animation.
    /// Its address says whether this Mac draws the glass (`GLASS_DRAWS`).
    pub glass: bool,
    /// The page takes clicks in drag areas. Without this, a press there
    /// starts moving the window straight away.
    pub drag_area_clicks: bool,
}

pub const UI: Page = Page {
    host: "ui",
    messages: true,
    embeds_views: true,
    anchors: true,
    in_tabs: false,
    relayed: false,
    wheel_phases: true,
    icons: true,
    glass: true,
    drag_area_clicks: true,
};

/// The window the user goes through before the app is theirs
/// (onboarding.rs).
pub const ONBOARDING: Page = Page {
    host: "onboarding",
    messages: true,
    embeds_views: false,
    anchors: false,
    in_tabs: false,
    relayed: false,
    wheel_phases: false,
    icons: true,
    glass: false,
    drag_area_clicks: true,
};

/// The Settings window (settings/window.rs) uses Liquid Glass for Back and
/// Forward and a pane's search. It takes clicks in its title bar, so that a
/// click beside a search closes it, as one anywhere else does.
pub const SETTINGS: Page = Page {
    host: "settings",
    messages: true,
    embeds_views: false,
    anchors: false,
    in_tabs: false,
    relayed: false,
    wheel_phases: false,
    icons: false,
    glass: true,
    drag_area_clicks: true,
};

pub const GAME: Page = Page {
    host: "game",
    messages: false,
    embeds_views: false,
    anchors: false,
    in_tabs: true,
    relayed: false,
    wheel_phases: false,
    icons: false,
    glass: false,
    drag_area_clicks: false,
};

/// Bringing the user's things over from another browser, in a tab. It calls
/// the app through Wren Components (extensions/bridge.rs), as a tab has no
/// messages.
pub const MIGRATE: Page = Page {
    host: "migrate",
    messages: false,
    embeds_views: false,
    anchors: false,
    in_tabs: true,
    relayed: true,
    wheel_phases: false,
    icons: true,
    glass: false,
    drag_area_clicks: false,
};

/// Wren's controls, colours and type in a tab, drawn on a theme the page
/// picks, for working on how they look.
pub const DESIGN: Page = Page {
    host: "design",
    messages: false,
    embeds_views: false,
    anchors: false,
    in_tabs: true,
    relayed: false,
    wheel_phases: false,
    icons: false,
    glass: false,
    drag_area_clicks: false,
};

// One for each folder of src/renderer/pages, which are what Vite builds and
// what the renderer knows as the app's own (`__PAGES__`, vite.config.ts).
pub const PAGES: [&Page; 6] = [&UI, &ONBOARDING, &SETTINGS, &GAME, &MIGRATE, &DESIGN];

const _: () = assert!(
    valid_relayed_pages(&PAGES),
    "a relayed page must have in_tabs: true and messages: false"
);

const fn valid_relayed_pages(pages: &[&Page]) -> bool {
    let mut i = 0;
    while i < pages.len() {
        if pages[i].relayed && (!pages[i].in_tabs || pages[i].messages) {
            return false;
        }
        i += 1;
    }
    true
}

/// Finds a relayed page by its `wren://<host>` origin.
pub fn relayed_by_origin(origin: &str) -> Option<&'static Page> {
    let host = origin.strip_prefix(SCHEME)?.strip_prefix("://")?;
    PAGES
        .iter()
        .copied()
        .find(|page| page.relayed && page.host == host)
}

// `FOLDERS`, the folders of src/renderer/pages, as build.rs finds them.
include!(concat!(env!("OUT_DIR"), "/pages.rs"));

const _: () = assert!(
    same_hosts(&PAGES, FOLDERS),
    "src/renderer/pages and `PAGES` differ: give each page's folder a `Page`"
);

/// Whether each page has a folder of its own: each folder is the host of just
/// one page, and there are as many of each (no two folders share a name).
const fn same_hosts(pages: &[&Page], folders: &[&str]) -> bool {
    if pages.len() != folders.len() {
        return false;
    }
    let mut i = 0;
    while i < folders.len() {
        let (mut j, mut on) = (0, 0);
        while j < pages.len() {
            on += same(pages[j].host, folders[i]) as usize;
            j += 1;
        }
        if on != 1 {
            return false;
        }
        i += 1;
    }
    true
}

/// `a == b`, which a `const fn` cannot write.
const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

impl Page {
    pub fn url(&self) -> String {
        format!("{SCHEME}://{}/", self.host)
    }

    /// A web view of the page in `profile`, for a window of the app's own
    /// (`platform::PageWindow`): the browser's UI, see-through where the
    /// page draws nothing, and dragging the window where the page lets it.
    pub fn web_view(&self, profile: &Profile) -> Option<WebView> {
        let draws_glass = self.glass && WebView::can_draw_glass();
        // Every Mac makes the web view with glass, for its Core Animation
        // blurs, whether glass draws or not. Windows draws no glass, and a
        // web view made with it draws nothing more.
        let glass = self.glass && (cfg!(target_os = "macos") || draws_glass);
        let options = WebViewOptions {
            kind: WebViewKind::BrowserUi,
            // Only Toggle UI Devtools opens the UI's DevTools, not Inspect.
            disallow_user_devtools_activation: true,
            messages: self.messages,
            embeds_views: self.embeds_views,
            anchors: self.anchors,
            wheel_phases: self.wheel_phases,
            glass,
            drags_window: true,
            drag_area_clicks: self.drag_area_clicks,
            transparent: true,
            ..Default::default()
        };
        let mut url = self.url();
        if draws_glass {
            url.push_str(GLASS_DRAWS);
        }
        WebView::new(profile, &url, &options)
    }
}

/// Where the pages' files come from.
#[derive(Clone)]
pub enum Source {
    /// The renderer compiled into the executable, so it is covered by the
    /// app's code signature.
    Embedded,
    /// Vite's dev server, at this address. Debug builds only: a release build
    /// has no code to reach it.
    #[cfg(debug_assertions)]
    DevServer(String),
}

impl Source {
    /// The dev server named by WREN_DEV_URL, in a debug build only: a
    /// shipped app serves only what it carries.
    pub fn from_env() -> Source {
        #[cfg(debug_assertions)]
        if let Ok(url) = std::env::var("WREN_DEV_URL") {
            return Source::DevServer(url.trim_end_matches('/').to_owned());
        }
        Source::Embedded
    }

    /// Chromium switches for pages from the dev server: Local Network
    /// Access would refuse their live updates from localhost, as a web view
    /// cannot ask, and their console goes to the terminal.
    pub fn chromium_switches(&self) -> Vec<String> {
        match self {
            Source::Embedded => Vec::new(),
            #[cfg(debug_assertions)]
            Source::DevServer(_) => vec![
                "--disable-features=LocalNetworkAccessChecks".into(),
                "--enable-logging=stderr".into(),
                "--log-level=0".into(),
            ],
        }
    }
}

/// The state for serving `wren://`: where files come from, the dev server
/// fetcher pool in debug builds, and the cached icons and tab images.
#[derive(Clone)]
pub struct Pages {
    source: Source,
    #[cfg(debug_assertions)]
    dev_server: Option<Rc<dev_server::DevServer>>,
    pub icons: icons::Icons,
    /// Pictures of the tabs' pages.
    pub previews: tab_images::TabImages,
    /// The artwork of what the tabs play.
    pub artwork: tab_images::TabImages,
}

impl Pages {
    pub fn new(source: Source) -> Pages {
        #[cfg(debug_assertions)]
        let dev_server = match &source {
            Source::DevServer(_) => Some(Rc::new(dev_server::DevServer::start())),
            Source::Embedded => None,
        };
        Pages {
            source,
            #[cfg(debug_assertions)]
            dev_server,
            icons: icons::Icons::default(),
            previews: tab_images::TabImages::previews(),
            artwork: tab_images::TabImages::artwork(),
        }
    }

    // Answers wren://<host>/<path> for a page. Its address with no path is
    // its entry, pages/<host>/index.html in the renderer.
    pub fn serve(&self, request: SchemeRequest) {
        let url = request.url();
        let Some((host, path)) = url
            .strip_prefix(SCHEME)
            .and_then(|rest| rest.strip_prefix("://"))
            .map(|rest| rest.split_once('/').unwrap_or((rest, "")))
        else {
            let _ = request.respond(SchemeResponse::Failure(SchemeFailure::NotFound));
            return;
        };
        let Some(page) = PAGES.iter().find(|page| page.host == host) else {
            let _ = request.respond(SchemeResponse::Failure(SchemeFailure::NotFound));
            return;
        };
        if !page.in_tabs && request.web_view().is_none() {
            let _ = request.respond(SchemeResponse::Failure(SchemeFailure::AccessDenied));
            return;
        }
        let path = path.split('#').next().unwrap_or("");
        // Another page's files are not this one's: a tab must not show the
        // UI's page on the game's address.
        if let Some(rest) = path.strip_prefix("pages/")
            && !rest.starts_with(&format!("{host}/"))
        {
            let _ = request.respond(SchemeResponse::Failure(SchemeFailure::NotFound));
            return;
        }
        let entry;
        let path = if path.is_empty() || path.starts_with('?') {
            entry = format!("pages/{host}/index.html{path}");
            &entry
        } else {
            path
        };
        // The icons the app names to a page, and the images of the UI's tabs,
        // come from the app, whatever serves its files.
        if page.icons
            && let Some(name) = path.strip_prefix(icons::PATH)
        {
            let _ = request.respond(self.icons.serve(name));
            return;
        }
        if page.host == UI.host
            && let Some(name) = path.strip_prefix(tab_images::PREVIEWS_PATH)
        {
            let _ = request.respond(self.previews.serve(name));
            return;
        }
        if page.host == UI.host
            && let Some(name) = path.strip_prefix(tab_images::ARTWORK_PATH)
        {
            let _ = request.respond(self.artwork.serve(name));
            return;
        }
        match &self.source {
            #[cfg(debug_assertions)]
            Source::DevServer(server) => {
                if let Some(dev_server) = &self.dev_server {
                    dev_server.proxy(
                        request,
                        format!("{server}/{path}"),
                        policy::of(&self.source),
                    );
                }
            }
            Source::Embedded => {
                let mut response = embedded::file(path);
                policy::apply(&mut response, &policy::of(&self.source));
                let _ = request.respond(response);
            }
        }
    }
}
