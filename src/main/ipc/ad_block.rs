// Each profile's ad blocker (extensions/ad_block.rs): whether it is on, and
// turning it on or off, as the Library does. Chromium keeps it, so its
// extensions page turns it on or off too; `adBlock.changed` tells every window
// either way.

use serde::Serialize;
use ts_rs::TS;
use wren::{MainThread, Profile, ProfileKind, WebView};

use super::contract::{contract, on_later, send};
use crate::app::State;
use crate::features::extensions::ad_block::{self, AdBlock};

contract! {
    /// The profile's ad blocker, or null while it has none (it installs as the
    /// profile first loads). A profile with no window is loaded to be asked.
    call GetAdBlock = "adBlock.get" { profile_id: String } -> Option<AdBlock>;
    /// Turns it on or off, and answers with it after. Fails while it can't be
    /// changed.
    call SetAdBlock = "adBlock.set" { profile_id: String, enabled: bool } -> Option<AdBlock>;
    /// A profile's ad blocker changed, here, in another window, or on
    /// Chromium's extensions page.
    event AdBlockChanged = "adBlock.changed" (AdBlockChange);
}

/// A profile's ad blocker as it is now: null while it has none.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AdBlockChange {
    profile_id: String,
    ad_block: Option<AdBlock>,
}

pub fn handle(web_view: &WebView, mt: MainThread) {
    on_later(web_view, &mt, |mt, of: GetAdBlock, answer| {
        ad_block::read(*mt, &of.profile_id, |result| {
            answer.give(result.map_err(|error| error.to_string()));
        });
    });

    // Every window is told by the change that follows (`broadcast_ad_block`).
    on_later(web_view, &mt, |mt, set: SetAdBlock, answer| {
        ad_block::set(*mt, &set.profile_id, set.enabled, |result| {
            answer.give(result.map_err(|error| error.to_string()));
        });
    });
}

/// Tells every window's page the profile's ad blocker, as its extensions
/// changed: maybe not the ad blocker, which the page passes by.
pub fn broadcast_ad_block(state: &State, profile: &Profile) {
    if profile.kind() != ProfileKind::Persistent {
        return;
    }
    let change = AdBlockChange {
        profile_id: profile.id(),
        ad_block: ad_block::state(profile),
    };
    for window in state.windows.all() {
        send::<AdBlockChanged>(&window.page.web_view, &change);
    }
}
