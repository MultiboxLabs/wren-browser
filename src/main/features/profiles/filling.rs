// Chromium's password manager and its autofill, each of which the user turns
// on or off for every profile at once (`Settings::password_manager` and
// `Settings::autofill`). Chromium keeps both in each profile; the app keeps
// the settings, and each profile is made to follow them as it loads, and as
// a setting changes while it is loaded. A profile that is not loaded is left
// until it is, so none is loaded to be told.
//
// Autofill turned on or off on a profile's chrome://settings is the setting
// changed: the app keeps it, and every other profile follows. Chromium tells
// of no such change to the password manager.

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use wren::{Error, MainThread, Profile, ProfileKind};

use crate::app::State;
use crate::db::{Settings, SettingsChange};
use crate::features::settings;

/// What Chromium fills in a page, which a setting turns on or off.
#[derive(Clone, Copy, Debug)]
pub enum Filler {
    /// Passwords.
    PasswordManager,
    /// Addresses, payment methods and the values typed before in a field.
    Autofill,
}

/// The filling settings as last known, and the persistent profiles currently
/// loaded.
#[derive(Clone)]
pub(crate) struct Filling(Rc<Inner>);

struct Inner {
    // Each setting, as the app was last told it.
    password_manager: Cell<bool>,
    autofill: Cell<bool>,
    // The persistent profiles loaded, by ID.
    loaded: RefCell<HashSet<String>>,
}

impl Filling {
    pub(crate) fn new(settings: &Settings) -> Filling {
        Filling(Rc::new(Inner {
            password_manager: Cell::new(settings.password_manager),
            autofill: Cell::new(settings.autofill),
            loaded: RefCell::default(),
        }))
    }

    fn setting(&self, filler: Filler) -> &Cell<bool> {
        match filler {
            Filler::PasswordManager => &self.0.password_manager,
            Filler::Autofill => &self.0.autofill,
        }
    }
}

// A filler as a profile has it.
struct InProfile {
    on: bool,
    // Policy sets it, and the profile refuses to change it.
    managed: bool,
}

impl Filler {
    const ALL: [Filler; 2] = [Filler::PasswordManager, Filler::Autofill];

    // For the errors Wren prints.
    fn name(self) -> &'static str {
        match self {
            Filler::PasswordManager => "password manager",
            Filler::Autofill => "autofill",
        }
    }

    fn in_profile(self, profile: &Profile) -> Result<InProfile, Error> {
        match self {
            Filler::PasswordManager => profile.password_manager_state().map(|state| InProfile {
                on: state.on,
                managed: state.managed,
            }),
            Filler::Autofill => profile.autofill_state().map(|state| InProfile {
                on: state.on,
                managed: state.managed,
            }),
        }
    }

    fn set_in(self, profile: &Profile, on: bool) -> Result<(), Error> {
        match self {
            Filler::PasswordManager => profile.set_password_manager(on),
            Filler::Autofill => profile.set_autofill(on),
        }
    }
}

/// Follows a profile Chromium loaded (`ChangeKind::ProfileOpened`), and
/// tells it the settings. The pages' own, ephemeral profile fills nothing,
/// and an off-the-record profile follows its original.
pub fn opened(state: &State, profile: &Profile) {
    if profile.kind() != ProfileKind::Persistent {
        return;
    }
    state
        .profiles
        .filling
        .0
        .loaded
        .borrow_mut()
        .insert(profile.id());
    for filler in Filler::ALL {
        follow(&state.profiles.filling, filler, profile);
    }
}

/// Forgets a profile that closed: it is told again as it loads again.
pub fn closed(state: &State, profile_id: &str) {
    state
        .profiles
        .filling
        .0
        .loaded
        .borrow_mut()
        .remove(profile_id);
}

/// Drops any loaded profile ID that is no longer in Chromium's profile list.
pub(super) fn retain_listed(filling: &Filling, listed: &HashSet<String>) {
    filling
        .0
        .loaded
        .borrow_mut()
        .retain(|id| listed.contains(id));
}

/// Keeps a setting as it changed, and tells every profile loaded.
pub fn set(state: &State, mt: MainThread, filler: Filler, on: bool) {
    let filling = &state.profiles.filling;
    filling.setting(filler).set(on);
    let loaded: Vec<String> = filling.0.loaded.borrow().iter().cloned().collect();
    for id in loaded {
        let filling = filling.clone();
        mt.open_profile(Some(&id), move |profile| match profile {
            Ok(profile) => follow(&filling, filler, &profile),
            Err(error) => eprintln!(
                "Wren could not set a profile's {}: {error:?}",
                filler.name()
            ),
        });
    }
}

/// Takes autofill turned on or off in `profile` (`ChangeKind::Autofill`).
/// One the app did not turn so was turned so on chrome://settings: it is
/// the setting changed, which every window is told of and every profile
/// follows. Where policy sets it, it is that profile's alone.
pub fn autofill_changed(state: &State, mt: MainThread, profile: &Profile) {
    if !state
        .profiles
        .filling
        .0
        .loaded
        .borrow()
        .contains(&profile.id())
    {
        return;
    }
    let Ok(now) = Filler::Autofill.in_profile(profile) else {
        return;
    };
    if now.managed || now.on == state.profiles.filling.0.autofill.get() {
        return;
    }
    let change = SettingsChange {
        autofill: Some(now.on),
        ..SettingsChange::default()
    };
    if let Err(error) = settings::update(state, mt, change) {
        eprintln!("Wren could not keep the autofill setting: {error}");
    }
}

// Turns `filler` on or off in the profile, as its setting is, unless it is
// so already. Policy may keep it as it is, which is no error.
fn follow(filling: &Filling, filler: Filler, profile: &Profile) {
    let on = filling.setting(filler).get();
    let done = filler.in_profile(profile).and_then(|now| {
        if now.on == on {
            return Ok(());
        }
        filler.set_in(profile, on)
    });
    match done {
        Ok(()) | Err(Error::NotAllowed) => {}
        Err(error) => eprintln!(
            "Wren could not set a profile's {}: {error:?}",
            filler.name()
        ),
    }
}

#[cfg(test)]
impl Filling {
    pub(super) fn mark_loaded(&self, id: &str) {
        self.0.loaded.borrow_mut().insert(id.to_owned());
    }

    pub(super) fn is_loaded(&self, id: &str) -> bool {
        self.0.loaded.borrow().contains(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retain_listed_prunes_unlisted_loaded_profiles() {
        let filling = Filling::new(&Settings::default());
        filling.mark_loaded("a");
        filling.mark_loaded("b");
        let listed: HashSet<String> = ["a".to_owned(), "c".to_owned()].into_iter().collect();
        retain_listed(&filling, &listed);
        assert!(filling.is_loaded("a"));
        assert!(!filling.is_loaded("b"));
        assert!(!filling.is_loaded("c"));
    }
}
