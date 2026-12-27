// What the pages that bring things over list before a run (ipc/migrate.rs):
// where the page is, the browsers installed with their profiles, and what
// each profile has. wren://migrate and onboarding ask alike. Another
// browser's files are read on a thread, and the answer comes back on the
// main thread.

use serde::Serialize;
use ts_rs::TS;
use wren::{MainThread, Profile, ProfileListEntry};

use super::{Landing, ReadError, SourceProfile, SpaceCount, SpaceSurvey, Survey};
use crate::app::main_thread::MainOnce;
use crate::app::{State, strings};
use crate::pages::icons::Icons;

/// A profile of the user's in Wren.
#[derive(Serialize, TS)]
pub struct WrenProfile {
    id: String,
    name: String,
}

impl From<&ProfileListEntry> for WrenProfile {
    fn from(entry: &ProfileListEntry) -> WrenProfile {
        WrenProfile {
            id: entry.id.clone(),
            name: entry.name.clone(),
        }
    }
}

/// Where the page is.
#[derive(Serialize, TS)]
#[ts(rename = "MigrateContext")]
pub struct Context {
    /// Its tab is incognito, where nothing is brought over.
    incognito: bool,
    /// The profile its tab is in; an incognito tab's original.
    profile: Option<WrenProfile>,
    /// Every profile there is, which the user's other profiles may land in.
    profiles: Vec<WrenProfile>,
}

/// The size a source's icon is drawn at, in points: the largest a page
/// shows it, wren://migrate's sky, its body 84 in the margin around it
/// (pages/migrate/source-icon.tsx).
const SOURCE_ICON_SIZE: f64 = 112.0;

/// Pixels per point a source's icon is drawn at, for Retina displays.
const SOURCE_ICON_SCALE: f64 = 2.0;

/// Why some or all of a source's data could not be read yet.
#[derive(Clone, Copy, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum AccessNeeded {
    /// What the user must allow for Wren to read what macOS keeps from it.
    FullDiskAccess,
    /// The browser holds its files open, on Windows.
    BrowserOpen,
}

/// A browser installed with a real profile, as the page lists it; or one
/// whose profiles macOS keeps from Wren, with none until the user allows it.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "MigrateSource")]
pub struct ListedSource {
    id: &'static str,
    name: &'static str,
    /// Its app's icon's ID (`iconUrl`).
    icon: String,
    /// It keeps spaces, with their pinned tabs, which come over as Wren's.
    keeps_spaces: bool,
    profiles: Vec<ListedProfile>,
    /// Why its profiles could not be read.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    access: Option<AccessNeeded>,
}

/// One of a source's real profiles.
#[derive(Serialize, TS)]
#[ts(rename = "SourceProfile")]
struct ListedProfile {
    id: String,
    name: String,
    /// Where it lands unless the user says otherwise: a new profile of its
    /// name, or the one it came into before.
    landing: Landing,
    /// Its picture's ID (`iconUrl`), if it has one.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    picture: Option<String>,
}

/// What a profile has, as the page takes it: a thing it has none of is
/// left out.
#[derive(Serialize, TS)]
#[ts(rename = "Survey")]
pub struct ListedSurvey {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    spaces: Option<ListedSpaces>,
    #[serde(skip_serializing_if = "is_zero")]
    #[ts(as = "Option<usize>", optional)]
    bookmarks: usize,
    /// Pages visited in the past 90 days.
    #[serde(skip_serializing_if = "is_zero")]
    #[ts(as = "Option<usize>", optional)]
    history: usize,
    /// Sites signed in to.
    #[serde(skip_serializing_if = "is_zero")]
    #[ts(as = "Option<usize>", optional)]
    cookies: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    #[ts(as = "Option<Vec<ListedExtension>>", optional)]
    extensions: Vec<ListedExtension>,
    /// Why the rest could not be read.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    access: Option<AccessNeeded>,
}

/// A profile's spaces as the page takes them.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "SurveyedSpaces")]
enum ListedSpaces {
    /// The source locks them with the key the run asks for, so they are
    /// counted only as they come over (`SpaceSurvey::Locked`).
    Locked,
    #[serde(untagged)]
    Counted(SpaceCount),
}

/// An extension of the source's from the Chrome Web Store.
#[derive(Serialize, TS)]
#[ts(rename = "StoreExtension")]
struct ListedExtension {
    id: String,
    name: String,
    /// Its icon's ID (`iconUrl`); empty if it has none.
    icon: String,
    /// It is on in the source, so it is chosen to start with.
    enabled: bool,
}

fn is_zero(count: &usize) -> bool {
    *count == 0
}

/// Where a page is: `here`, the profile it is in, if it is in one.
pub fn context(mt: MainThread, here: Option<&Profile>, incognito: bool) -> Context {
    let listed = mt.profile_list();
    let id = here.map(Profile::id);
    Context {
        incognito,
        profile: listed
            .iter()
            .find(|entry| Some(&entry.id) == id.as_ref())
            .map(WrenProfile::from),
        profiles: listed.iter().map(WrenProfile::from).collect(),
    }
}

/// The browsers installed with a real profile, or whose profiles macOS
/// keeps from Wren until the user allows it, each with its profiles and
/// where each lands unless the user says otherwise: `answer` gets them.
/// `here` is the Wren profile the page is in, if it is in one. The apps'
/// icons are drawn here; their profiles are read on a thread.
pub fn sources(
    state: &State,
    mt: MainThread,
    here: Option<String>,
    answer: impl FnOnce(Vec<ListedSource>) + 'static,
) {
    let installed = super::installed_sources(SOURCE_ICON_SIZE, SOURCE_ICON_SCALE);
    let wren = mt.profile_list();
    let icons = state.pages.icons.clone();
    on_a_thread(
        move || {
            installed
                .into_iter()
                .filter_map(|(source, icon)| {
                    let (profiles, access) = match source.profiles() {
                        Ok(found) if !found.is_empty() => (found, None),
                        Err(ReadError::NoAccess) => {
                            (Vec::new(), Some(AccessNeeded::FullDiskAccess))
                        }
                        Err(ReadError::InUse) => (Vec::new(), Some(AccessNeeded::BrowserOpen)),
                        _ => return None,
                    };
                    // Each with its picture's PNG, read here, off the main
                    // thread.
                    let profiles: Vec<_> = profiles
                        .into_iter()
                        .map(|profile| {
                            let picture = profile
                                .picture
                                .as_ref()
                                .and_then(|file| std::fs::read(file).ok());
                            (profile, picture)
                        })
                        .collect();
                    Some((source, icon, profiles, access))
                })
                .collect::<Vec<_>>()
        },
        move |_, found| {
            let listed = found
                .into_iter()
                .map(|(source, icon, profiles, access)| {
                    let about = source.about();
                    ListedSource {
                        id: about.id,
                        name: about.name,
                        icon: icons.id(icon),
                        keeps_spaces: source.keeps_spaces(),
                        profiles: profiles
                            .into_iter()
                            .map(|(profile, picture)| ListedProfile {
                                id: profile.id.clone(),
                                name: shown_name(&profile, about.name),
                                landing: suggested_landing(
                                    &profile,
                                    about.name,
                                    here.as_deref(),
                                    &wren,
                                ),
                                picture: picture.map(|png| icons.id(png)),
                            })
                            .collect(),
                        access,
                    }
                })
                .collect();
            answer(listed);
        },
    );
}

/// What profile `profile` of source `source` has: `answer` gets it, or why
/// it could not be read.
pub fn survey(
    state: &State,
    source: &str,
    profile: String,
    answer: impl FnOnce(Result<ListedSurvey, String>) + 'static,
) {
    let Some(source) = super::source(source) else {
        return answer(Err(strings::import::errors::NOT_INSTALLED.into()));
    };
    let icons = state.pages.icons.clone();
    on_a_thread(
        move || {
            let profile = source.profile(&profile).ok()??;
            Some(source.survey(&profile))
        },
        move |_, survey| {
            answer(
                survey
                    .map(|survey| listed_survey(&icons, survey))
                    .ok_or_else(|| strings::import::errors::PROFILE_NOT_THERE.into()),
            )
        },
    );
}

// A source's profile's name as Wren shows it: one the source named itself
// ("Person 1") is named for the source.
fn shown_name(profile: &SourceProfile, source: &str) -> String {
    if profile.default_name {
        source.to_owned()
    } else {
        profile.name.clone()
    }
}

// Where a source's profile lands unless the user says otherwise: the Wren
// profile of its name it came into before, if there is one other than
// `here` (the profile bringing it over), or else a new one of its name.
fn suggested_landing(
    profile: &SourceProfile,
    source: &str,
    here: Option<&str>,
    wren: &[ProfileListEntry],
) -> Landing {
    let name = shown_name(profile, source);
    match wren.iter().find(|existing| {
        existing.name.eq_ignore_ascii_case(&name) && Some(existing.id.as_str()) != here
    }) {
        Some(existing) => Landing::Existing {
            id: existing.id.clone(),
        },
        None => Landing::New { name },
    }
}

// Its extensions' icons are named for the page to fetch.
fn listed_survey(icons: &Icons, survey: Survey) -> ListedSurvey {
    ListedSurvey {
        spaces: match survey.spaces {
            Some(SpaceSurvey::Counted(count)) if count.spaces > 0 => {
                Some(ListedSpaces::Counted(count))
            }
            Some(SpaceSurvey::Locked) => Some(ListedSpaces::Locked),
            _ => None,
        },
        bookmarks: survey.bookmarks,
        history: survey.history,
        cookies: survey.cookie_sites,
        extensions: survey
            .extensions
            .into_iter()
            .map(|extension| ListedExtension {
                id: extension.id,
                name: extension.name,
                icon: extension.icon.map(|png| icons.id(png)).unwrap_or_default(),
                enabled: extension.enabled,
            })
            .collect(),
        access: if survey.no_access {
            Some(AccessNeeded::FullDiskAccess)
        } else if survey.in_use {
            Some(AccessNeeded::BrowserOpen)
        } else {
            None
        },
    }
}

// Does `work` on a thread of its own, then gives what it made to `then` on
// the main thread.
fn on_a_thread<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
    then: impl FnOnce(MainThread, T) + 'static,
) {
    let then = MainOnce::new(then);
    std::thread::spawn(move || {
        let value = work();
        let _ = wren::post_to_main_thread(move |mt| {
            if let Some(then) = then.take() {
                then(mt, value);
            }
        });
    });
}
