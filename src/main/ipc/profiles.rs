// The user's profiles: the list Chromium keeps, and making, renaming and
// deleting them, each done by profiles/. The Library shows them.

use serde::Serialize;
use ts_rs::TS;
use wren::{MainThread, ProfileListEntry, WebView};

use super::WindowRef;
use super::contract::{contract, on, on_later, on_later_try};
use crate::features::profiles;
use crate::features::windows;

contract! {
    /// The user's profiles, in Chromium's order.
    call List = "profiles.list" {} -> Vec<Entry>;
    /// Makes one, with no space, and answers with it once it is made. Fails
    /// for a name that is empty.
    call Create = "profiles.create" { name: String } -> Entry;
    /// Opens a window for one: on its most recent space, or with none, on the
    /// profile. Fails for one that is gone.
    call OpenWindow = "profiles.openWindow" { id: String } -> ();
    /// Renames one, answering once Chromium has its new name. Fails for a name
    /// that is empty.
    call Rename = "profiles.rename" { id: String, name: String } -> ();
    /// Deletes one, with its data and its spaces, once its windows have
    /// closed. Fails for the last profile, or if a page keeps its tab open.
    call Delete = "profiles.delete" { id: String } -> ();
}

/// A profile Chromium lists.
#[derive(Serialize, TS)]
#[ts(rename = "ProfileEntry")]
pub struct Entry {
    id: String,
    name: String,
    /// Its avatar's colour: #rrggbb.
    color: &'static str,
}

impl From<ProfileListEntry> for Entry {
    fn from(entry: ProfileListEntry) -> Entry {
        Entry {
            color: profiles::avatar(&entry.id),
            id: entry.id,
            name: entry.name,
        }
    }
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    on(web_view, window, move |_, _: List| Ok(list(mt)));

    on_later_try(web_view, window, move |page, create: Create, answer| {
        let state = page.state()?;
        profiles::create(&state, mt, &create.name, move |made| {
            answer.give(made.and_then(|id| {
                profiles::entry(mt, &id)
                    .map(Entry::from)
                    .ok_or_else(|| "The new profile is not in the list.".into())
            }));
        });
        Ok(())
    });

    on(web_view, window, move |page, of: OpenWindow| {
        windows::open_for_profile(&page.state()?, mt, of.id)
    });

    on_later(web_view, window, move |_, rename: Rename, answer| {
        profiles::rename(mt, &rename.id, &rename.name, move |renamed| {
            answer.give(renamed);
        });
    });

    on_later_try(web_view, window, move |page, of: Delete, answer| {
        let state = page.state()?;
        profiles::delete(&state, mt, &of.id, move |deleted| answer.give(deleted));
        Ok(())
    });
}

fn list(mt: MainThread) -> Vec<Entry> {
    mt.profile_list().into_iter().map(Entry::from).collect()
}
