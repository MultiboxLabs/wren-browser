// Onboarding: a window of its own that the user goes through before the app
// is theirs, on the first run and after Reset Onboarding (the DEVELOPMENT
// menu). Until it is finished no browser window opens, the user's profile
// is not opened, and the main menu has nothing of the browser's; the app
// starts (`State::start`) once it is. Its page is pages/onboarding, which
// says when the user is done (ipc/onboarding.rs). The user may bring their
// things over from another browser in it, as on wren://migrate.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use serde::Deserialize;
use ts_rs::TS;
use wren::{MainThread, ProfileListEntry};

use crate::app::{State, strings};
use crate::db::{Db, FirstSpace, SettingsChange, SpaceChange};
use crate::features::analytics;
use crate::features::commands;
use crate::features::extensions::ad_block;
use crate::features::import::Landing;
use crate::features::import::run::{self, Plan, RunState, Stage};
use crate::features::profiles;
use crate::features::settings;
use crate::ipc;
use crate::pages::ONBOARDING;
use crate::platform::{PageWindow, WindowKind, WindowSize};

/// What `onboarding` keeps between calls: its window while open, whether
/// the database had no record of a prior run at startup, and whether the
/// unused startup profile has already been deleted during this session.
pub struct Onboarding {
    window: RefCell<Option<Rc<PageWindow>>>,
    is_first_run: bool,
    startup_deleted: Cell<bool>,
}

impl Onboarding {
    /// Captures first-run state from `db` before `note_version` writes
    /// `lastVersion`.
    pub fn new(db: &Db) -> Onboarding {
        Onboarding {
            window: RefCell::default(),
            is_first_run: db.is_first_run(),
            startup_deleted: Cell::new(false),
        }
    }
}

/// The window's content, which the user cannot resize, as a setup
/// assistant's.
const SIZE: (f64, f64) = (920.0, 640.0);

/// What the user chose in onboarding, which the app takes as they finish.
#[derive(Debug, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "OnboardingChoices")]
pub struct Choices {
    /// Their first space's icon and theme; neither if they did not choose
    /// them, as when their spaces come over from another browser.
    pub space: FirstSpace,
    /// Whether ads and trackers are blocked, as they are unless the user
    /// says not: in every profile there is, and in each made after.
    pub ad_block: bool,
    /// Whether Wren saves and fills in passwords in every profile, as it
    /// does unless the user says not: the Password Manager setting.
    pub password_manager: bool,
}

/// The onboarding window, while it is open.
pub fn window(state: &State) -> Option<Rc<PageWindow>> {
    state.onboarding.window.borrow().clone()
}

/// Whether the onboarding window is open.
pub fn is_open(state: &State) -> bool {
    state.onboarding.window.borrow().is_some()
}

/// Opens the onboarding window, which shows itself once its page has
/// drawn. Closing it quits the app, which is not the user's until they
/// are done. False if it could not be opened.
pub(crate) fn open(state: &Rc<State>, mt: MainThread) -> bool {
    let Some(profile) = state.ui_profile.borrow().clone() else {
        return false;
    };
    let Some(web_view) = ONBOARDING.web_view(&profile) else {
        return false;
    };
    let page = Rc::new(PageWindow::open(
        web_view,
        // The first step's title, as the step shows it.
        strings::onboarding::get_started::TITLE,
        WindowSize::Fixed(SIZE),
        WindowKind::Window,
        move || {
            mt.quit();
            false
        },
    ));
    ipc::handle_onboarding(&page, state, mt);
    let weak = Rc::downgrade(&page);
    page.watch_active(mt, move |active| {
        if let Some(page) = weak.upgrade() {
            page.set_active(active);
            ipc::show_active(&page, active);
        }
    });
    analytics::watch_page_crashes(state, &page);
    *state.onboarding.window.borrow_mut() = Some(page);
    commands::update_main_menu(state, mt);
    true
}

/// Gives the first space what onboarding chose for it: updates the most
/// recently used space if one exists already, or stashes the choice in the
/// database for the first space `profiles::sync` creates.
fn apply_first_space(db: &Db, chosen: FirstSpace) -> Result<(), String> {
    let chosen = chosen.checked()?;
    match db.most_recent_space()? {
        Some(space) => {
            let change = SpaceChange {
                name: None,
                icon: chosen.icon,
                theme: chosen.theme,
            };
            db.update_space(space.id, change).map(drop)
        }
        None => db.set_first_space(chosen),
    }
}

/// The user is done: what they chose is kept, it is noted, and the app
/// starts as it does when there is no onboarding. The window goes once
/// the page's call is over, not inside it.
pub(crate) fn finish(state: &Rc<State>, mt: MainThread, choices: Choices) {
    if !is_open(state) {
        return;
    }
    if let Err(error) = apply_first_space(&state.db, choices.space) {
        eprintln!("Wren could not give the first space what was chosen for it: {error}");
    }
    // Kept as the settings: the ad blocker's as the one a new profile
    // starts with, and the password manager applied to loaded profiles (and
    // remaining profiles as they load) by `settings::update`.
    let change = SettingsChange {
        block_ads_in_new_profiles: Some(choices.ad_block),
        password_manager: Some(choices.password_manager),
        ..SettingsChange::default()
    };
    if let Err(error) = settings::update_from_onboarding(state, mt, change) {
        eprintln!("Wren could not keep the settings chosen in onboarding: {error}");
    }
    // Profiles created before onboarding finished (imported or after Reset
    // Onboarding) also follow the ad blocker choice.
    ad_block::set_in_every_profile(mt, choices.ad_block);
    if let Err(error) = state.db.set_onboarded(true) {
        eprintln!("Wren could not note that onboarding is done: {error}");
    }
    let weak = Rc::downgrade(state);
    mt.later(move |mt| {
        let Some(state) = weak.upgrade() else { return };
        let Some(window) = state.onboarding.window.take() else {
            return;
        };
        commands::update_main_menu(&state, mt);
        state.start(mt);
        drop(window);
    });
}

// Rewrites onboarding landings so every profile lands in a new Wren profile:
// `Landing::Existing` becomes a new profile of that profile's name, and
// `Landing::This` (which has no tab profile in onboarding) becomes a new
// profile instead of failing asynchronously in `land/profiles.rs`.
fn rewrite_landings(plan: &mut Plan, listed: &[ProfileListEntry]) {
    for profile in &mut plan.profiles {
        match &profile.landing {
            Landing::Existing { id } => {
                if let Some(existing) = listed.iter().find(|entry| &entry.id == id) {
                    profile.landing = Landing::New {
                        name: existing.name.clone(),
                    };
                }
            }
            Landing::This => {
                profile.landing = Landing::New {
                    name: strings::import::names::IMPORTED_PROFILE.to_owned(),
                };
            }
            Landing::New { .. } => {}
        }
    }
}

/// Starts bringing `plan` over from onboarding (ipc/migrate.rs), and
/// answers the run as it starts. Each profile lands in a new Wren
/// profile of its name, and the window hears how the run goes
/// (`migrate.progress`). Once the run has brought them over, the profile
/// Wren started on goes, if it is provably unused on a genuine first run,
/// and Wren Runtime starts on another (`Wren_OpenProfile(NULL)`).
/// The window hears that the run has finished only once it is gone, so
/// the app never starts on it.
pub(crate) fn import(
    state: &Rc<State>,
    mt: MainThread,
    mut plan: Plan,
) -> Result<RunState, String> {
    if window(state).is_none() {
        return Err("Onboarding is over.".into());
    }
    let listed = mt.profile_list();
    let profiles_before = listed.len();
    rewrite_landings(&mut plan, &listed);
    let weak = Rc::downgrade(state);
    let deleting = Cell::new(false);
    let watch = Rc::new(move |run: &RunState| {
        let Some(state) = weak.upgrade() else { return };
        if !run.finished || run.stopped {
            tell(&state, run);
        } else if !deleting.replace(true) {
            delete_startup_profile(&state, mt, profiles_before, run.clone());
        }
    });
    run::start(state, None, plan, Some(watch))
}

struct StartupDeleteCheck<'a> {
    fell_back: bool,
    is_first_run: bool,
    startup_deleted: bool,
    profiles_before: usize,
    profiles_after: usize,
    run: &'a RunState,
    startup_is_empty: bool,
    startup_has_cookies: bool,
}

fn run_landed(run: &RunState) -> bool {
    run.finished && !run.stopped && run.things.iter().any(|thing| thing.state == Stage::Landed)
}

fn can_consider_deleting_startup(
    fell_back: bool,
    is_first_run: bool,
    startup_deleted: bool,
    profiles_before: usize,
    profiles_after: usize,
    run: &RunState,
) -> bool {
    !fell_back
        && is_first_run
        && !startup_deleted
        && profiles_after > 1
        && profiles_after > profiles_before
        && run_landed(run)
}

fn can_delete_startup_profile(check: &StartupDeleteCheck<'_>) -> bool {
    can_consider_deleting_startup(
        check.fell_back,
        check.is_first_run,
        check.startup_deleted,
        check.profiles_before,
        check.profiles_after,
        check.run,
    ) && check.startup_is_empty
        && !check.startup_has_cookies
}

// Deletes the profile Wren started on only when it is provably unused on a
// genuine first run and the import actually created a replacement profile and
// landed data, then tells the window that `run` has finished.
fn delete_startup_profile(
    state: &Rc<State>,
    mt: MainThread,
    profiles_before: usize,
    run: RunState,
) {
    let profiles_after = mt.profile_list().len();
    if !can_consider_deleting_startup(
        state.db.fell_back(),
        state.onboarding.is_first_run,
        state.onboarding.startup_deleted.get(),
        profiles_before,
        profiles_after,
        &run,
    ) {
        return tell(state, &run);
    }
    let state = state.clone();
    mt.open_profile(None, move |result| {
        let startup = match result {
            Ok(startup) => startup,
            Err(error) => {
                eprintln!("Wren could not open the profile it started on: {error:?}");
                return tell(&state, &run);
            }
        };
        let id = startup.id();
        let startup_is_empty = state.db.profile_is_empty(&id).unwrap_or_else(|error| {
            eprintln!("Wren could not read the profile it started on: {error}");
            false
        });
        if !startup_is_empty {
            return tell(&state, &run);
        }
        let checked = state.clone();
        let profile = startup.clone();
        startup.cookies(None, move |cookies| {
            let startup_has_cookies = !matches!(cookies, Ok(ref list) if list.is_empty());
            let check = StartupDeleteCheck {
                fell_back: checked.db.fell_back(),
                is_first_run: checked.onboarding.is_first_run,
                startup_deleted: checked.onboarding.startup_deleted.get(),
                profiles_before,
                profiles_after: mt.profile_list().len(),
                run: &run,
                startup_is_empty,
                startup_has_cookies,
            };
            if !can_delete_startup_profile(&check) {
                return tell(&checked, &run);
            }
            let finished = checked.clone();
            profiles::delete_profile(&checked, mt, profile, move |result| {
                match result {
                    Ok(()) => finished.onboarding.startup_deleted.set(true),
                    Err(error) => {
                        eprintln!("Wren could not delete the profile it started on: {error:?}");
                    }
                }
                tell(&finished, &run);
            });
        });
    });
}

// Tells the onboarding window how the run is going.
fn tell(state: &State, run: &RunState) {
    if let Some(page) = window(state) {
        ipc::send_migrate_progress_in(&page.web_view, run);
    }
}

/// Reset Onboarding: the app forgets that the user went through it, and
/// quits, so the next run starts with it again. The windows open now
/// are kept, and come back once it is done.
pub fn reset(state: &State, mt: MainThread) {
    match state.db.set_onboarded(false) {
        Ok(()) => mt.quit(),
        Err(error) => eprintln!("Wren could not reset onboarding: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use crate::db::{DEFAULT_ICON, SpaceTheme, test_db as db};
    use crate::features::import::run::{Thing, ThingProgress};

    fn entry(id: &str, name: &str) -> ProfileListEntry {
        ProfileListEntry {
            id: id.into(),
            name: name.into(),
            avatar: 0,
        }
    }

    fn landed_run() -> RunState {
        RunState {
            source: "chrome".into(),
            things: vec![ThingProgress {
                thing: Thing::Bookmarks,
                state: Stage::Landed,
                done: 3,
                total: 3,
                note: None,
            }],
            finished: true,
            stopped: false,
        }
    }

    #[test]
    fn the_first_space_is_made_with_what_was_chosen_before_it() {
        let db = db();
        let listed = RefCell::default();
        let chosen = FirstSpace {
            icon: Some("lucide:leaf".into()),
            theme: Some(SpaceTheme::default_for("#0a84ff")),
        };
        assert!(db.most_recent_space().unwrap().is_none());
        apply_first_space(&db, chosen.clone()).unwrap();
        profiles::sync_in(&db, &listed, &[entry("a", "Alpha")]);
        let space = db.most_recent_space().unwrap().unwrap();
        assert_eq!(Some(space.icon), chosen.icon);
        assert_eq!(Some(space.theme), chosen.theme);
        // Only the first: the choice is used up.
        assert_eq!(db.take_first_space(), FirstSpace::default());
    }

    #[test]
    fn a_space_there_already_takes_what_was_chosen_at_once() {
        let db = db();
        let listed = RefCell::default();
        profiles::sync_in(&db, &listed, &[entry("a", "Alpha")]);
        let theme = SpaceTheme::default_for("#0a84ff");
        let chosen = FirstSpace {
            icon: None,
            theme: Some(theme.clone()),
        };
        apply_first_space(&db, chosen).unwrap();
        // What was not chosen, it keeps.
        let space = db.most_recent_space().unwrap().unwrap();
        assert_eq!(space.icon, DEFAULT_ICON);
        assert_eq!(space.theme, theme);
        assert_eq!(db.take_first_space(), FirstSpace::default());
    }

    #[test]
    fn rewrite_landings_converts_this_and_existing_to_new() {
        let listed = [entry("Default", "Personal")];
        let mut plan: Plan = serde_json::from_str(
            r#"{
                "source": "chrome",
                "profiles": [
                    { "id": "p1", "landing": { "kind": "this" } },
                    { "id": "p2", "landing": { "kind": "existing", "id": "Default" } },
                    { "id": "p3", "landing": { "kind": "new", "name": "Work" } },
                    { "id": "p4", "landing": { "kind": "existing", "id": "Missing" } }
                ],
                "things": ["bookmarks"],
                "extensions": []
            }"#,
        )
        .unwrap();

        rewrite_landings(&mut plan, &listed);

        assert_eq!(
            plan.profiles[0].landing,
            Landing::New {
                name: strings::import::names::IMPORTED_PROFILE.to_owned(),
            }
        );
        assert_eq!(
            plan.profiles[1].landing,
            Landing::New {
                name: "Personal".into(),
            }
        );
        assert_eq!(
            plan.profiles[2].landing,
            Landing::New {
                name: "Work".into(),
            }
        );
        assert_eq!(
            plan.profiles[3].landing,
            Landing::Existing {
                id: "Missing".into(),
            }
        );
    }

    #[test]
    fn delete_startup_profile_requires_every_safety_condition() {
        let ok_run = landed_run();
        let base = || StartupDeleteCheck {
            fell_back: false,
            is_first_run: true,
            startup_deleted: false,
            profiles_before: 1,
            profiles_after: 2,
            run: &ok_run,
            startup_is_empty: true,
            startup_has_cookies: false,
        };
        assert!(can_delete_startup_profile(&base()));

        assert!(!can_delete_startup_profile(&StartupDeleteCheck {
            fell_back: true,
            ..base()
        }));
        assert!(!can_delete_startup_profile(&StartupDeleteCheck {
            is_first_run: false,
            ..base()
        }));
        assert!(!can_delete_startup_profile(&StartupDeleteCheck {
            startup_deleted: true,
            ..base()
        }));
        assert!(!can_delete_startup_profile(&StartupDeleteCheck {
            profiles_before: 0,
            profiles_after: 1,
            ..base()
        }));
        assert!(!can_delete_startup_profile(&StartupDeleteCheck {
            profiles_before: 2,
            profiles_after: 2,
            ..base()
        }));
        assert!(!can_delete_startup_profile(&StartupDeleteCheck {
            startup_is_empty: false,
            ..base()
        }));
        assert!(!can_delete_startup_profile(&StartupDeleteCheck {
            startup_has_cookies: true,
            ..base()
        }));

        let mut stopped = landed_run();
        stopped.stopped = true;
        assert!(!can_delete_startup_profile(&StartupDeleteCheck {
            run: &stopped,
            ..base()
        }));

        let mut unfinished = landed_run();
        unfinished.finished = false;
        assert!(!can_delete_startup_profile(&StartupDeleteCheck {
            run: &unfinished,
            ..base()
        }));

        let mut all_failed = landed_run();
        all_failed.things[0].state = Stage::Failed;
        assert!(!can_delete_startup_profile(&StartupDeleteCheck {
            run: &all_failed,
            ..base()
        }));
    }
}
