// Which Wren profile each of a source's profiles lands in: the tab's own, one
// of the user's others, or a new one of its name, made as the Library makes
// one (profiles/mod.rs).

use std::rc::Rc;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use wren::{MainThread, Profile};

use crate::app::{State, strings};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Landing {
    This,
    Existing { id: String },
    New { name: String },
}

/// The profile `landing` names, opened, and whether it was made for this;
/// `done` gets it later, from the event loop. `this` is the page's tab's,
/// which `Landing::This` names: none where there is no such page.
pub fn resolve(
    mt: MainThread,
    state: &Rc<State>,
    this: Option<&Profile>,
    landing: &Landing,
    done: impl FnOnce(Result<(Profile, bool), String>) + 'static,
) {
    match landing {
        Landing::This => done(
            this.map(|this| (this.clone(), false))
                .ok_or_else(|| strings::import::errors::NO_PROFILE_HERE.into()),
        ),
        Landing::Existing { id } => {
            if !mt.profile_list().iter().any(|entry| entry.id == *id) {
                return done(Err(strings::import::errors::LANDING_GONE.into()));
            }
            mt.open_profile(Some(id), move |result| {
                done(result.map(|profile| (profile, false)).map_err(|error| {
                    strings::import::errors::could_not_open_profile(format!("{error:?}"))
                }))
            });
        }
        Landing::New { name } => {
            let name = match name.trim() {
                "" => strings::import::names::IMPORTED_PROFILE,
                name => name,
            };
            let state = state.clone();
            mt.create_profile(Some(name), move |result| {
                state.db.sync_profiles(&mt.profile_list());
                crate::features::spaces::changed(&state);
                done(result.map(|profile| (profile, true)).map_err(|error| {
                    strings::import::errors::could_not_make_profile(format!("{error:?}"))
                }))
            });
        }
    }
}
