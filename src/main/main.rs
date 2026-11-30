mod analytics;
mod app;
mod clipboard;
mod db;
mod downloads;
mod extensions;
mod import;
mod ipc;
mod menus;
mod onboarding;
mod pages;
mod peeks;
mod perf;
mod pins;
mod platform;
mod profiles;
mod settings;
mod sidebar;
mod spaces;
mod tabs;
mod updates;
mod windows;

use std::rc::Rc;

use wren::{ExitStatus, Scheme, SchemePrivileges, Startup};

use crate::app::channel::{self, Channel};
use crate::app::{State, Wren, strings};
use crate::pages::{SCHEME, Source};
use crate::perf::Perf;

/// The name of the profile Chromium makes at the first launch, in place of
/// the one Chromium would choose. The first space is named for it too
/// (`default_space`).
const STARTUP_PROFILE_NAME: &str = strings::sidebar::spaces::PERSONAL;

fn main() {
    let channel = Channel::current();
    let perf = Perf::from_env(channel);
    let folder = match perf {
        Some(_) => Perf::DATA_FOLDER,
        None => channel.data_folder(),
    };
    let data = platform::data_dir().join(folder);
    analytics::catch_panics(data.clone(), channel, perf.is_some());
    // A performance run is a Dev build's, so its key is in memory too.
    let mut startup = Startup::new(data.to_string_lossy(), channel.keychain());
    startup.keychain_name = Some(channel::KEYCHAIN_NAME.into());
    startup.startup_profile_name = Some(STARTUP_PROFILE_NAME.into());
    startup.channel = channel.chromium();
    channel.brand(&mut startup);
    startup.schemes = vec![Scheme::new(
        SCHEME,
        SchemePrivileges::STANDARD | SchemePrivileges::SECURE | SchemePrivileges::FETCH,
    )];
    let source = Source::from_env();
    startup.development_switches = source.development_switches();
    if let Some(perf) = &perf {
        startup
            .development_switches
            .extend(perf.development_switches());
    }
    extensions::components::ship(&mut startup);
    // Not in a performance run, which measures the app alone.
    if perf.is_none() {
        extensions::ad_block::ship(&mut startup);
    }
    let state = Rc::new(State::new(data, channel, perf));
    let status = wren::run(
        startup,
        Wren {
            state: state.clone(),
            source,
        },
    );
    // Drops the pages and their windows before the process ends.
    drop(state);
    std::process::exit(if status == ExitStatus::Normal {
        0
    } else {
        status as i32
    });
}
