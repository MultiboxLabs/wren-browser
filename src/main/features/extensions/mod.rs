// The extensions the app ships, each in a file that is the only one to know
// it: the ad blocker, which the user may turn off, and Wren Components,
// which they never see. The extensions' own files are in the repository's
// extensions/ folder (`wren-app.json` bundles them). bridge.rs answers the
// pages Wren Components relays to the app. The user's own have buttons, which
// a page draws (ipc/extensions.rs) and this pins.

pub mod ad_block;
pub mod bridge;
pub mod components;

use wren::{Browser, Profile, ProfileExtensionsRequest, ProfileKind};

use crate::app::State;
use crate::features::analytics::Event;
use crate::features::import;
use crate::ipc;

/// What `extensions/` keeps between calls: where the ad blocker was shipped
/// in `Startup::extensions`, Wren Components' native-port router, and active
/// relayed-page sessions.
pub struct Extensions {
    pub(crate) ad_block_at: Option<usize>,
    pub(crate) ports: components::Ports,
    pub(crate) bridge: bridge::Bridge,
}

impl Extensions {
    pub fn new(ad_block_at: Option<usize>) -> Extensions {
        Extensions {
            ad_block_at,
            ports: components::Ports::default(),
            bridge: bridge::Bridge::default(),
        }
    }
}

/// Which of the app's extensions a profile gets, for
/// `App::profile_extensions`: the ad blocker and Wren Components, in every
/// profile but the pages', the one ephemeral profile. The ad blocker starts
/// on in a new profile as the setting says. Chromium waits for the answer,
/// and allows no call of Wren Runtime's here.
pub fn for_profile(state: &State, request: &mut ProfileExtensionsRequest) {
    let gets = request.kind != ProfileKind::Ephemeral;
    for extension in &mut request.extensions {
        extension.gets = gets;
    }
    let block_ads = match state.db.settings() {
        Ok(settings) => settings.block_ads_in_new_profiles,
        Err(error) => {
            eprintln!("Wren could not read settings for a new profile's extensions: {error}");
            true
        }
    };
    ad_block::on_install(state, request, block_ads);
}

/// Reacts to `ChangeKind::Extensions` for `profile`: updates pages on its ad
/// blocker state and retries pinning any extensions brought over by migration.
pub fn changed(state: &State, profile: &Profile) {
    ipc::broadcast_ad_block(state, profile);
    import::pin_waiting_extensions(state, profile);
}

/// Pins the button of extension `id` to the address field in `browser`'s
/// profile, or unpins it, and counts which.
pub fn set_pinned(state: &State, browser: &Browser, id: &str, pinned: bool) -> Result<(), String> {
    browser
        .profile()
        .ok_or("The Browser has no profile.")?
        .set_extension_pinned(id, pinned)
        .map_err(|error| error.to_string())?;
    state.analytics.record(Event::ExtensionPinned { pinned });
    Ok(())
}
