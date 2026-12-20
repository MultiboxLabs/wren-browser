// Every browser the user may bring their things over from, by name, as the
// user looks for theirs: each its engine, configured, or a browser built on
// one. A folder is under the platform's local or roaming data folder
// (Application Support on macOS; %LOCALAPPDATA% or %APPDATA% on Windows),
// and a key is the Keychain item a Chromium-based browser keeps its cookies'
// key in on macOS (unused on Windows, which reads Local State's DPAPI key).

use super::browsers::arc::Arc;
use super::browsers::dia::Dia;
use super::browsers::zen::Zen;
use super::engines::chromium::{Chromium, KeyItem};
use super::engines::gecko::Gecko;
use super::engines::safari::Safari;
use super::source::{About, Source};

const fn about(id: &'static str, name: &'static str, app: &'static str) -> About {
    About { id, name, app }
}

const fn key(service: &'static str, account: &'static str) -> KeyItem {
    KeyItem { service, account }
}

const NO_KEY: KeyItem = key("", "");

static MAC_ARC: Arc = Arc::new(Chromium::new(
    about("arc", "Arc", "company.thebrowser.Browser"),
    "Arc/User Data",
    key("Arc Safe Storage", "Arc"),
));
static MAC_BRAVE: Chromium = Chromium::new(
    about("brave", "Brave", "com.brave.Browser"),
    "BraveSoftware/Brave-Browser",
    key("Brave Safe Storage", "Brave"),
);
static MAC_CHROME: Chromium = Chromium::new(
    about("chrome", "Chrome", "com.google.Chrome"),
    "Google/Chrome",
    key("Chrome Safe Storage", "Chrome"),
);
static MAC_DIA: Dia = Dia::new(Chromium::new(
    about("dia", "Dia", "company.thebrowser.dia"),
    "Dia/User Data",
    key("Dia Safe Storage", "Dia"),
));
static MAC_EDGE: Chromium = Chromium::new(
    about("edge", "Edge", "com.microsoft.edgemac"),
    "Microsoft Edge",
    key("Microsoft Edge Safe Storage", "Microsoft Edge"),
);
static MAC_FIREFOX: Gecko = Gecko::new(
    about("firefox", "Firefox", "org.mozilla.firefox"),
    "Firefox",
);
static MAC_HELIUM: Chromium = Chromium::new(
    about("helium", "Helium", "net.imput.helium"),
    "net.imput.helium",
    key("Helium Storage Key", "Helium"),
);
static MAC_OPERA: Chromium = Chromium::new(
    about("opera", "Opera", "com.operasoftware.Opera"),
    "com.operasoftware.Opera",
    key("Opera Safe Storage", "Opera"),
)
.with_one_profile()
.in_roaming_data_dir();
static MAC_SAFARI: Safari = Safari::new(about("safari", "Safari", "com.apple.Safari"));
static MAC_VIVALDI: Chromium = Chromium::new(
    about("vivaldi", "Vivaldi", "com.vivaldi.Vivaldi"),
    "Vivaldi",
    key("Vivaldi Safe Storage", "Vivaldi"),
);
static MAC_ZEN: Zen = Zen::new(Gecko::new(
    about("zen", "Zen", "app.zen-browser.zen"),
    "zen",
));

macro_rules! win_msix_locator {
    ($name:literal) => {
        concat!("package:", $name, "_")
    };
}

macro_rules! win_msix_folder {
    ($name:literal, $publisher:literal, $tail:literal) => {
        concat!(
            "Packages/",
            $name,
            "_",
            $publisher,
            "/LocalCache/Local/",
            $tail
        )
    };
}

static WIN_ARC: Arc = Arc::new(
    Chromium::new(
        about("arc", "Arc", win_msix_locator!("TheBrowserCompany.Arc")),
        win_msix_folder!("TheBrowserCompany.Arc", "ttt1ap7aakyb4", "Arc/User Data"),
        NO_KEY,
    )
    .with_fallback_folder("Arc/User Data"),
);
static WIN_BRAVE: Chromium = Chromium::new(
    about("brave", "Brave", "brave.exe"),
    "BraveSoftware/Brave-Browser/User Data",
    NO_KEY,
);
static WIN_CHROME: Chromium = Chromium::new(
    about("chrome", "Chrome", "chrome.exe"),
    "Google/Chrome/User Data",
    NO_KEY,
);
static WIN_DIA: Dia = Dia::new(
    Chromium::new(
        about(
            "dia",
            "Dia",
            concat!(win_msix_locator!("TheBrowserCompany.Dia"), ";dia.exe"),
        ),
        win_msix_folder!("TheBrowserCompany.Dia", "ttt1ap7aakyb4", "Dia/User Data"),
        NO_KEY,
    )
    .with_fallback_folder("Dia/User Data"),
);
static WIN_EDGE: Chromium = Chromium::new(
    about("edge", "Edge", "msedge.exe"),
    "Microsoft/Edge/User Data",
    NO_KEY,
);
static WIN_FIREFOX: Gecko = Gecko::new(
    about("firefox", "Firefox", "firefox.exe"),
    "Mozilla/Firefox",
);
static WIN_HELIUM: Chromium = Chromium::new(
    about(
        "helium",
        "Helium",
        "helium.exe;local:imput/Helium/Application/helium.exe",
    ),
    "imput/Helium/User Data",
    NO_KEY,
);
static WIN_OPERA: Chromium = Chromium::new(
    about(
        "opera",
        "Opera",
        "opera.exe;launcher.exe;local:Programs/Opera/opera.exe",
    ),
    "Opera Software/Opera Stable",
    NO_KEY,
)
.with_one_profile()
.in_roaming_data_dir();
static WIN_VIVALDI: Chromium = Chromium::new(
    about(
        "vivaldi",
        "Vivaldi",
        "vivaldi.exe;local:Vivaldi/Application/vivaldi.exe",
    ),
    "Vivaldi/User Data",
    NO_KEY,
);
static WIN_ZEN: Zen = Zen::new(Gecko::new(about("zen", "Zen", "zen.exe"), "zen"));

const MAC_SOURCES: &[&dyn Source] = &[
    &MAC_ARC,
    &MAC_BRAVE,
    &MAC_CHROME,
    &MAC_DIA,
    &MAC_EDGE,
    &MAC_FIREFOX,
    &MAC_HELIUM,
    &MAC_OPERA,
    &MAC_SAFARI,
    &MAC_VIVALDI,
    &MAC_ZEN,
];

const WINDOWS_SOURCES: &[&dyn Source] = &[
    &WIN_ARC,
    &WIN_BRAVE,
    &WIN_CHROME,
    &WIN_DIA,
    &WIN_EDGE,
    &WIN_FIREFOX,
    &WIN_HELIUM,
    &WIN_OPERA,
    &WIN_VIVALDI,
    &WIN_ZEN,
];

pub static SOURCES: &[&dyn Source] = if cfg!(target_os = "macos") {
    MAC_SOURCES
} else if cfg!(target_os = "windows") {
    WINDOWS_SOURCES
} else {
    &[]
};

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn both_platform_source_lists_are_ordered_and_well_formed() {
        for list in [MAC_SOURCES, WINDOWS_SOURCES] {
            let mut ids = HashSet::new();
            let names: Vec<&str> = list.iter().map(|source| source.about().name).collect();
            let mut sorted = names.clone();
            sorted.sort();
            assert_eq!(names, sorted);
            for source in list {
                let about = source.about();
                assert!(ids.insert(about.id), "duplicate id {}", about.id);
                assert!(
                    !about.app.is_empty(),
                    "missing app locator for {}",
                    about.id
                );
            }
        }
        assert!(MAC_SOURCES.iter().any(|s| s.about().id == "safari"));
        assert!(!WINDOWS_SOURCES.iter().any(|s| s.about().id == "safari"));
    }

    #[test]
    fn windows_locators_follow_documented_syntax() {
        for source in WINDOWS_SOURCES {
            let parts: Vec<&str> = source.about().app.split(';').collect();
            assert!(!parts.is_empty());
            for part in parts {
                assert!(
                    part.starts_with("package:")
                        || part.starts_with("local:")
                        || part.ends_with(".exe"),
                    "unexpected Windows locator {part:?} for {}",
                    source.about().id
                );
            }
        }
    }
}
