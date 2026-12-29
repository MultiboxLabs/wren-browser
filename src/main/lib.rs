mod app;
mod db;
mod features;
mod ipc;
mod menus;
mod pages;
mod platform;
mod testing;

use std::rc::Rc;

use wren::{DialogLook, ExitStatus, PictureInPictureLook, Scheme, SchemePrivileges, Startup};

use crate::app::channel::{self, Channel};
use crate::app::{State, Wren, strings};
use crate::pages::{SCHEME, Source};
use crate::testing::Perf;

/// The name of the profile Chromium makes at the first launch, in place of
/// the one Chromium would choose. The first space is named for it too
/// (`features::profiles::default_space`).
const STARTUP_PROFILE_NAME: &str = strings::sidebar::spaces::PERSONAL;

/// Chromium switches every launch passes. Wren has no account to sync to, so
/// Chromium's sync is off, and so are its Gemini and AI Mode features. Wren
/// puts videos in Picture in Picture itself (tabs/auto_pip.rs), so Chromium is
/// kept from choosing one, and from doing it as a window is covered.
const CHROMIUM_SWITCHES: &[&str] = &[
    "--disable-sync",
    "--disable-features=Glic,ApiGlicPrivate,AllowAiModeMatches,\
     BrowserInitiatedAutomaticPictureInPicture,AutoPictureInPictureOnWindowOccluded",
];

/// Folds every `--disable-features=` switch into one, in the place of the
/// first. Chromium reads only the last of them, so a second would turn the
/// first's features back on.
fn merge_disabled_features(switches: Vec<String>) -> Vec<String> {
    const PREFIX: &str = "--disable-features=";
    let features: Vec<&str> = switches
        .iter()
        .filter_map(|switch| switch.strip_prefix(PREFIX))
        .collect();
    let merged = format!("{PREFIX}{}", features.join(","));
    let mut merged = Some(merged);
    switches
        .into_iter()
        .filter_map(|switch| {
            if switch.starts_with(PREFIX) {
                merged.take()
            } else {
                Some(switch)
            }
        })
        .collect()
}

pub fn run() -> ExitStatus {
    // First: a launch the installer makes for one of its hooks ends here.
    platform::windows_installer_hooks();
    let channel = Channel::current();
    let perf = Perf::from_env(channel);
    let folder = match &perf {
        Some(perf) => perf.data_folder(),
        None => channel.data_folder().into(),
    };
    let data = platform::data_dir().join(folder);
    features::analytics::catch_panics(data.clone(), channel, perf.is_some());
    // A performance run is a Dev build's, so its key is in memory too.
    let mut startup = Startup::new(data.to_string_lossy(), channel.keychain());
    startup.keychain_name = Some(channel::KEYCHAIN_NAME.into());
    startup.startup_profile_name = Some(STARTUP_PROFILE_NAME.into());
    startup.channel = channel.chromium();
    startup.dialog_look = DialogLook::Platform;
    startup.picture_in_picture_look = PictureInPictureLook::Platform;
    startup.sign_in_with_apple = true;
    channel.brand(&mut startup);
    startup.schemes = vec![Scheme::new(
        SCHEME,
        SchemePrivileges::STANDARD | SchemePrivileges::SECURE | SchemePrivileges::FETCH,
    )];
    let source = Source::from_env();
    let mut switches: Vec<String> = CHROMIUM_SWITCHES.iter().map(|s| s.to_string()).collect();
    switches.extend(source.chromium_switches());
    if let Some(perf) = &perf {
        switches.extend(perf.chromium_switches());
        if perf.stays_behind() {
            platform::stay_behind();
        }
    }
    startup.chromium_switches = merge_disabled_features(switches);
    features::extensions::components::ship(&mut startup);
    // Not in a performance run, which measures the app alone, unless it asks.
    let ad_block_at = perf
        .as_ref()
        .is_none_or(Perf::blocks_ads)
        .then(|| features::extensions::ad_block::ship(&mut startup));
    let state = Rc::new(State::new(data, channel, perf, source, ad_block_at));
    let status = wren::run(
        startup,
        Wren {
            state: state.clone(),
        },
    );
    // Drops the pages and their windows before the process ends.
    drop(state);
    status
}

#[cfg(windows)]
wren::app_main!(run);

#[cfg(test)]
mod tests {
    use super::*;

    fn switches(list: &[&str]) -> Vec<String> {
        list.iter().map(|&switch| switch.into()).collect()
    }

    #[test]
    fn disabled_features_become_one_switch() {
        assert_eq!(
            merge_disabled_features(switches(&[
                "--a",
                "--disable-features=X,Y",
                "--b",
                "--disable-features=Z",
            ])),
            switches(&["--a", "--disable-features=X,Y,Z", "--b"])
        );
        assert_eq!(merge_disabled_features(switches(&["--a"])), ["--a"]);
    }
}
