// The ad blocker: uBlock Origin, which every profile gets, on until the user
// turns it off. Wren ships its own package of it
// (scripts/generate/sync-ublock.ts), which changes only with the app. Chromium
// keeps whether it is on in each profile, and the Library turns it on or off
// there. Only this file knows the extension.

use serde::Serialize;
use ts_rs::TS;
use wren::{
    AppExtension, Error, MainThread, ManifestV2, Profile, ProfileExtensionsRequest, ProfileKind,
    Startup,
};

use crate::app::State;
use crate::ipc;
use crate::platform;

/// The ID of Wren's package of uBlock Origin, which Wren's key gives it
/// (scripts/generate/sync-ublock.ts).
const ID: &str = "gdfkhjaoebkjbfemfdeioalngkafncbi";

/// Lists it among the app's extensions, and lets it run, though it is
/// Manifest V2, and in incognito windows too in a profile it is installed in
/// from now on. One that has it already keeps what the user chose there, on
/// chrome://extensions. Its file is in the app's resources (`wren-app.json`).
/// Returns its index in `startup.extensions`.
pub fn ship(startup: &mut Startup) -> usize {
    let crx = platform::resources_dir().join("uBlock0.crx");
    let at = startup.extensions.len();
    startup.extensions.push(AppExtension {
        allowed_in_incognito_on_install: true,
        ..AppExtension::bundled(crx.to_string_lossy(), true)
    });
    startup.manifest_v2 = ManifestV2::Listed;
    startup.manifest_v2_ids.push(ID.to_owned());
    at
}

/// Says whether it is on when Chromium installs it in the profile `request`
/// is for: a profile made from now on, as the setting says
/// (`block_ads_in_new_profiles`). A profile that has it keeps it as it is.
pub fn on_install(state: &State, request: &mut ProfileExtensionsRequest, on: bool) {
    if let Some(entry) = state
        .extensions
        .ad_block_at
        .and_then(|at| request.extensions.get_mut(at))
    {
        entry.enabled = on;
    }
}

/// The ad blocker in a profile, as Chromium has it.
#[derive(Clone, Copy, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AdBlock {
    enabled: bool,
    /// The user may turn it on or off: not while policy keeps it as it is,
    /// nor while Chromium turned it off for a reason of its own.
    can_change: bool,
}

/// The profile's ad blocker, as `then` gets it. A profile with no window is
/// loaded to be asked.
pub fn read(
    mt: MainThread,
    profile_id: &str,
    then: impl FnOnce(Result<Option<AdBlock>, Error>) + 'static,
) {
    mt.open_profile(Some(profile_id), move |profile| {
        then(profile.map(|profile| state(&profile)))
    });
}

/// Turns the profile's ad blocker on or off; `then` gets it after.
pub fn set(
    mt: MainThread,
    profile_id: &str,
    enabled: bool,
    then: impl FnOnce(Result<Option<AdBlock>, Error>) + 'static,
) {
    mt.open_profile(Some(profile_id), move |profile| {
        then(profile.and_then(|profile| {
            profile.set_extension_enabled(ID, enabled)?;
            Ok(state(&profile))
        }))
    });
}

/// Turns the ad blocker on or off in every profile Chromium lists, as
/// onboarding does with what the user chose there. A profile not made yet
/// takes it from the setting instead (`on_install`).
pub fn set_in_every_profile(mt: MainThread, enabled: bool) {
    for profile in mt.profile_list() {
        set(mt, &profile.id, enabled, move |result| {
            // One with no ad blocker yet answers None, and takes the
            // setting's once Chromium installs it.
            if let Err(error) = result {
                eprintln!("Wren could not turn a profile's ad blocker on or off: {error:?}");
            }
        });
    }
}

/// Tells every window's page about `profile`'s ad blocker state when `profile`
/// is persistent (off-the-record and ephemeral profiles have no toggle of
/// their own).
pub fn changed(state: &State, profile: &Profile) {
    if profile.kind() != ProfileKind::Persistent {
        return;
    }
    ipc::broadcast_ad_block(state, profile.id(), self::state(profile));
}

/// The ad blocker in the profile; None while it has none, as Chromium
/// installs it once the profile has loaded, or refused it.
pub fn state(profile: &Profile) -> Option<AdBlock> {
    let extension = profile
        .extensions()
        .ok()?
        .extensions
        .into_iter()
        .find(|extension| extension.id == ID)?;
    Some(AdBlock {
        enabled: extension.state.enabled,
        can_change: extension.state.can_change,
    })
}
