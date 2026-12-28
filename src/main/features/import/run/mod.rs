// The one run of bringing things over, which the app keeps, not the page: a
// page that opens during it shows it, and it goes on if its tab closes.
//
// It first reads, on a thread, which of the source's profiles come and how
// much each has (the totals the page shows progress against); then opens or
// makes the Wren profile each lands in; then brings each thing over in the
// page's order, profile by profile. A thing is read on a thread of its own
// and handed to the main thread in batches, where Wren takes it (steps.rs);
// the next step starts once the last batch has landed. Every change goes to
// the open migrate pages (`migrate.progress`), and to what started the run
// (`Watch`), as onboarding watches the run it starts.

mod steps;
mod types;

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet, VecDeque};
use std::rc::Rc;

use wren::{MainThread, Profile};

use self::steps::{
    Landed, cookies_landed, in_batches, install_extensions, land_bookmarks, land_spaces, whole,
};
pub use self::types::{Plan, RunState, Stage, Thing, ThingProgress, Watch};
use super::land::profiles::{self, Landing};
use super::source::{ReadError, Source, SourceProfile, SpaceSurvey, Survey};
use super::spawn_worker;
use crate::app::{State, strings};
use crate::features::analytics::{self, Event, ImportEnd, ThingEnd};
use crate::features::extensions::bridge::Here;
use crate::ipc;

/// A source's profile, with what it has, and the Wren profile it lands in.
struct Route {
    from: SourceProfile,
    survey: Survey,
    to: Profile,
    /// `to` was made for it.
    made: bool,
}

/// One step of a run: one thing of one of its routes.
#[derive(Clone, Copy)]
struct Step {
    run: u64,
    /// `Run::routes`' index.
    route: usize,
    thing: Thing,
}

/// Pure progress and completion state for a run's steps, kept separate from
/// Wren handles so state transitions can be tested directly.
struct Progress {
    view: RunState,
    routes_len: usize,
    /// Steps of each thing still to come or going.
    left: HashMap<Thing, usize>,
    /// Why each thing failed, a step at a time, for its note.
    failed: HashMap<Thing, Vec<String>>,
    /// How many routes failed completely (hit an error and landed nothing) per
    /// thing, incremented at most once per step.
    failed_steps: HashMap<Thing, usize>,
    /// How much of each thing was skipped, missing or left out across routes.
    skipped: HashMap<Thing, usize>,
    // The step going: whether its reading is over, how many of its batches
    // Wren has yet to answer, and whether it landed anything or hit an error.
    reading: bool,
    pending: usize,
    step_succeeded: bool,
    step_failed: bool,
}

impl Progress {
    fn new(source: String, things: &[Thing]) -> Self {
        let view = RunState {
            source,
            things: things
                .iter()
                .map(|thing| ThingProgress {
                    thing: *thing,
                    state: Stage::Waiting,
                    done: 0,
                    total: 0,
                    note: None,
                })
                .collect(),
            finished: false,
            stopped: false,
        };
        Self {
            view,
            routes_len: 0,
            left: HashMap::new(),
            failed: HashMap::new(),
            failed_steps: HashMap::new(),
            skipped: HashMap::new(),
            reading: false,
            pending: 0,
            step_succeeded: false,
            step_failed: false,
        }
    }

    fn set_routes(&mut self, routes_len: usize, totals: impl Fn(Thing) -> usize) {
        self.routes_len = routes_len;
        for progress in &mut self.view.things {
            progress.total = totals(progress.thing);
            self.left.insert(progress.thing, routes_len);
        }
    }

    fn fail_all(&mut self, why: &str) {
        for progress in &mut self.view.things {
            progress.state = Stage::Failed;
            progress.note = Some(why.to_owned());
        }
        self.view.finished = true;
        self.view.stopped = true;
    }

    fn begin_step(&mut self, thing: Thing) {
        self.reading = true;
        self.pending = 0;
        self.step_succeeded = false;
        self.step_failed = false;
        if let Some(progress) = self.thing_mut(thing) {
            progress.state = Stage::Flying;
        }
    }

    fn add_pending(&mut self) {
        self.pending += 1;
    }

    fn add_total(&mut self, thing: Thing, delta: usize) {
        if let Some(progress) = self.thing_mut(thing) {
            progress.total += delta;
        }
    }

    fn record_landed(&mut self, thing: Thing, count: usize) {
        if count > 0 {
            self.step_succeeded = true;
        }
        if let Some(progress) = self.thing_mut(thing) {
            progress.done += count;
        }
    }

    fn record_skipped(&mut self, thing: Thing, count: usize) {
        if count > 0 {
            *self.skipped.entry(thing).or_default() += count;
        }
    }

    fn record_failure(&mut self, thing: Thing, why: String) {
        self.step_failed = true;
        self.failed.entry(thing).or_default().push(why);
    }

    fn finish_batch(&mut self, thing: Thing, result: Result<Landed, String>) {
        self.pending = self.pending.saturating_sub(1);
        match result {
            Ok(Landed { count, refused }) => {
                self.record_skipped(thing, refused);
                self.record_landed(thing, count);
            }
            Err(error) => self.record_failure(thing, error),
        }
    }

    fn finish_read(&mut self, thing: Thing, why: Option<String>) {
        self.reading = false;
        if let Some(why) = why {
            self.record_failure(thing, why);
        }
    }

    // Finishes the current step once reading is over and every batch has been
    // answered; returns true when the step is done and the run should advance.
    fn try_finish_step(&mut self, thing: Thing) -> bool {
        if self.reading || self.pending > 0 {
            return false;
        }
        if self.step_failed && !self.step_succeeded {
            *self.failed_steps.entry(thing).or_default() += 1;
        }
        let left = self.left.get_mut(&thing).map(|left| {
            *left = left.saturating_sub(1);
            *left
        });
        if left != Some(0) {
            return true;
        }
        let failures = self.failed.remove(&thing).unwrap_or_default();
        let failed_steps = self.failed_steps.remove(&thing).unwrap_or_default();
        let skipped = self.skipped.remove(&thing).unwrap_or_default();
        let every_step_failed = self.routes_len > 0 && failed_steps >= self.routes_len;
        if let Some(progress) = self.thing_mut(thing) {
            progress.state = if every_step_failed {
                Stage::Failed
            } else {
                Stage::Landed
            };
            if let Some(first) = failures.into_iter().next() {
                progress.note = Some(first);
            } else if skipped > 0 {
                progress.note = Some(format_note(thing, skipped));
            }
            progress.total = progress.total.max(progress.done);
        }
        true
    }

    fn thing_mut(&mut self, thing: Thing) -> Option<&mut ThingProgress> {
        self.view
            .things
            .iter_mut()
            .find(|progress| progress.thing == thing)
    }
}

fn format_note(thing: Thing, count: usize) -> String {
    match thing {
        Thing::Spaces => strings::import::notes::spaces_there_already(count),
        Thing::Bookmarks => strings::import::notes::pinned_already(count),
        Thing::Extensions => strings::import::notes::not_in_store(count),
        Thing::History | Thing::Cookies => strings::import::notes::left_out(count),
    }
}

struct Run {
    /// Which run it is, so what a thread of an old one posts is let go.
    id: u64,
    progress: Progress,
    source: &'static dyn Source,
    /// The page's tab's Wren profile, which `Landing::This` names; none
    /// where there is no such page, as in onboarding.
    this: Option<Profile>,
    watch: Option<Watch>,
    extensions: HashSet<String>,
    routes: Vec<Route>,
    /// The steps to come, each one thing of one route (by its index).
    steps: VecDeque<(usize, Thing)>,
    /// The user would not let Wren have the source's key: nothing else
    /// locked with it is asked for again.
    key_refused: bool,
}

/// The active or last migration run, owned by `Import` on `State`.
pub(crate) struct RunStore {
    run: RefCell<Option<Run>>,
    next_id: Cell<u64>,
}

impl Default for RunStore {
    fn default() -> Self {
        Self {
            run: RefCell::new(None),
            next_id: Cell::new(1),
        }
    }
}

/// The run going, or the last one, if there has been one.
pub fn current(state: &State) -> Option<RunState> {
    state
        .import
        .run
        .run
        .borrow()
        .as_ref()
        .map(|run| run.progress.view.clone())
}

fn with<A>(state: &State, id: u64, f: impl FnOnce(&mut Run) -> A) -> Option<A> {
    state
        .import
        .run
        .run
        .borrow_mut()
        .as_mut()
        .filter(|run| run.id == id)
        .map(f)
}

// Out of `run`'s borrow, as a watch may read the run.
fn tell(state: &State, id: u64) {
    let Some((view, watch)) = with(state, id, |run| {
        (run.progress.view.clone(), run.watch.clone())
    }) else {
        return;
    };
    ipc::send_migrate_progress(state, &view);
    if let Some(watch) = watch {
        watch(&view);
    }
}

/// Starts a migration run requested by a `wren://migrate` tab, rejecting
/// incognito tabs and missing profiles before calling `start`.
pub fn start_from_tab(app: &Rc<State>, here: Here, plan: Plan) -> Result<RunState, String> {
    if here.incognito {
        return Err(strings::import::errors::INCOGNITO.into());
    }
    let this = here.profile.ok_or(strings::import::errors::PROFILE_GONE)?;
    start(app, Some(this), plan, None)
}

/// Starts bringing `plan` over, `Landing::This` into `this` (the page's
/// tab's), and answers the run as it starts. `watch` is told of every
/// change.
pub fn start(
    app: &Rc<State>,
    this: Option<Profile>,
    plan: Plan,
    watch: Option<Watch>,
) -> Result<RunState, String> {
    if current(app).is_some_and(|run| !run.finished) {
        return Err(strings::import::errors::ALREADY_RUNNING.into());
    }
    let source = super::source(&plan.source).ok_or(strings::import::errors::NOT_INSTALLED)?;
    if plan.profiles.is_empty() || plan.things.is_empty() {
        return Err(strings::import::errors::NOTHING_CHOSEN.into());
    }
    let next = &app.import.run.next_id;
    let id = next.replace(next.get() + 1);
    let mut things: Vec<Thing> = Vec::new();
    for thing in &plan.things {
        if !things.contains(thing) {
            things.push(*thing);
        }
    }
    let progress = Progress::new(plan.source.clone(), &things);
    let view = progress.view.clone();
    *app.import.run.run.borrow_mut() = Some(Run {
        id,
        progress,
        source,
        this,
        watch,
        extensions: plan.extensions.iter().cloned().collect(),
        routes: Vec::new(),
        steps: VecDeque::new(),
        key_refused: false,
    });
    // Which profiles come, and what each has, read on a thread.
    let wanted: Vec<(String, Landing)> = plan
        .profiles
        .into_iter()
        .map(|profile| (profile.id, profile.landing))
        .collect();
    let weak = Rc::downgrade(app);
    spawn_worker(
        move || {
            source
                .profiles()
                .map_err(|error| error.message(source.about().name))
                .map(|profiles| {
                    wanted
                        .into_iter()
                        .filter_map(|(id, landing)| {
                            let profile = profiles.iter().find(|profile| profile.id == id)?.clone();
                            let survey = source.survey(&profile);
                            Some((profile, survey, landing))
                        })
                        .collect()
                })
        },
        move |mt, outcome| {
            let Some(app) = weak.upgrade() else { return };
            let read = match outcome {
                Ok(read) => read,
                Err(panic) => {
                    eprintln!("Wren panicked surveying {}: {panic}", source.about().name);
                    Err(ReadError::Unreadable(panic).message(source.about().name))
                }
            };
            surveyed(&app, mt, id, things, read);
        },
    );
    Ok(view)
}

// What each profile has: the totals; then each lands somewhere, one after
// another.
fn surveyed(
    app: &Rc<State>,
    mt: MainThread,
    id: u64,
    things: Vec<Thing>,
    read: Result<Vec<(SourceProfile, Survey, Landing)>, String>,
) {
    let read = match read {
        Ok(read) if !read.is_empty() => read,
        Ok(_) => return fail_all(app, id, strings::import::errors::PROFILES_GONE),
        Err(error) => return fail_all(app, id, &error),
    };
    let counted = with(app, id, |run| {
        run.progress.set_routes(read.len(), |thing| {
            read.iter()
                .map(|(_, survey, _)| total(survey, thing, &run.extensions))
                .sum()
        });
        for thing in &things {
            for route in 0..read.len() {
                run.steps.push_back((route, *thing));
            }
        }
    });
    if counted.is_none() {
        return;
    }
    tell(app, id);
    land_profiles(app, mt, id, read.into_iter().collect());
}

fn total(survey: &Survey, thing: Thing, chosen: &HashSet<String>) -> usize {
    match thing {
        // Spaces locked with the key are counted as they come over.
        Thing::Spaces => match survey.spaces {
            Some(SpaceSurvey::Counted(count)) => count.pins,
            _ => 0,
        },
        Thing::Bookmarks => survey.bookmarks,
        Thing::History => survey.history,
        Thing::Cookies => survey.cookies,
        Thing::Extensions => survey
            .extensions
            .iter()
            .filter(|extension| chosen.contains(&extension.id))
            .count(),
    }
}

// Whether a profile's `thing` is locked with the source's key, which the
// user is asked for as it is read: its cookies, and its spaces if a survey
// could not count them.
fn locked_with_key(thing: Thing, survey: &Survey) -> bool {
    match thing {
        Thing::Cookies => true,
        Thing::Spaces => survey.spaces == Some(SpaceSurvey::Locked),
        _ => false,
    }
}

fn land_profiles(
    app: &Rc<State>,
    mt: MainThread,
    id: u64,
    mut left: VecDeque<(SourceProfile, Survey, Landing)>,
) {
    let Some((from, survey, landing)) = left.pop_front() else {
        return next(app, mt, id);
    };
    let Some(this) = with(app, id, |run| run.this.clone()) else {
        return;
    };
    let weak = Rc::downgrade(app);
    profiles::resolve(mt, app, this.as_ref(), &landing, move |result| {
        let Some(app) = weak.upgrade() else { return };
        match result {
            Ok((to, made)) => {
                with(&app, id, |run| {
                    run.routes.push(Route {
                        from,
                        survey,
                        to,
                        made,
                    })
                });
                land_profiles(&app, mt, id, left);
            }
            Err(error) => fail_all(&app, id, &error),
        }
    });
}

fn fail_all(state: &State, id: u64, why: &str) {
    with(state, id, |run| {
        run.progress.fail_all(why);
        run.steps.clear();
    });
    finished(state, id);
}

// The run is over: counts how it went, and tells the pages.
fn finished(state: &State, id: u64) {
    let ended = with(state, id, |run| {
        (run.source.about().id, run.progress.view.clone())
    });
    if let Some((source, view)) = ended {
        for event in ends(source, &view) {
            analytics::record(state, event);
        }
    }
    tell(state, id);
}

// What is counted of a run that is over. One that stopped tried none of its
// things, though each shows as failed.
fn ends(source: &'static str, view: &RunState) -> Vec<Event> {
    if view.stopped {
        let end = ImportEnd::Stopped;
        return vec![Event::ImportFinished { source, end }];
    }
    let end = ImportEnd::Finished;
    let mut events = vec![Event::ImportFinished { source, end }];
    events.extend(view.things.iter().map(|progress| Event::ImportThing {
        thing: progress.thing,
        end: match progress.state {
            Stage::Landed => ThingEnd::Landed,
            Stage::Waiting | Stage::Flying | Stage::Failed => ThingEnd::Failed,
        },
    }));
    events
}

// The next step, or the run is over.
fn next(app: &Rc<State>, mt: MainThread, id: u64) {
    let Some(next) = with(app, id, |run| run.steps.pop_front()) else {
        return;
    };
    let Some((route, thing)) = next else {
        with(app, id, |run| run.progress.view.finished = true);
        return finished(app, id);
    };
    let step = Step {
        run: id,
        route,
        thing,
    };
    let Some((source, from, to, key_refused)) = with(app, id, |run| {
        run.progress.begin_step(thing);
        let route = &run.routes[route];
        let key_refused = run.key_refused && locked_with_key(thing, &route.survey);
        (
            run.source,
            route.from.clone(),
            route.to.clone(),
            key_refused,
        )
    }) else {
        return;
    };
    tell(app, id);
    let name = source.about().name;
    // The user would not let Wren have the key it is locked with.
    if key_refused {
        return read_failed(app, mt, step, name, ReadError::Refused);
    }
    match thing {
        Thing::History => in_batches(
            app,
            step,
            name,
            // History leaves out what it does not keep, and that is no news.
            move |batch| source.history(&from, batch).map(|()| 0),
            |to, batch, landed| {
                to.add_history(batch, move |result| {
                    landed(result.map(Landed::all).map_err(|error| error.to_string()))
                })
            },
        ),
        Thing::Cookies => in_batches(
            app,
            step,
            name,
            move |batch| source.cookies(&from, batch),
            |to, batch, landed| {
                to.set_cookies(batch, move |result| {
                    landed(
                        result
                            .map(|results| cookies_landed(&results))
                            .map_err(|error| error.to_string()),
                    )
                })
            },
        ),
        // Their favicons are a nicety: without them, the pins come over all
        // the same.
        Thing::Bookmarks => whole(
            app,
            step,
            name,
            move || {
                source.bookmarks(&from).map(|bookmarks| {
                    bookmarks
                        .with_favicons(|pages| source.favicons(&from, pages).unwrap_or_default())
                })
            },
            land_bookmarks,
        ),
        Thing::Spaces => whole(
            app,
            step,
            name,
            move || {
                source.spaces(&from).map(|spaces| {
                    spaces.with_favicons(|pages| source.favicons(&from, pages).unwrap_or_default())
                })
            },
            land_spaces,
        ),
        Thing::Extensions => install_extensions(app, mt, step, &to),
    }
}

// Wren took a batch: so much more has landed, or it failed.
fn landed_batch(app: &Rc<State>, mt: MainThread, step: Step, result: Result<Landed, String>) {
    with(app, step.run, |run| {
        run.progress.finish_batch(step.thing, result);
    });
    tell(app, step.run);
    step_over(app, mt, step);
}

// The step's reading is over: the step is too, once its batches have landed.
fn read_over(app: &Rc<State>, mt: MainThread, step: Step, why: Option<String>) {
    with(app, step.run, |run| {
        run.progress.finish_read(step.thing, why);
    });
    step_over(app, mt, step);
}

// The step's thing could not be read, for `error`, which its note says.
// A key the user refused is not asked for again.
fn read_failed(app: &Rc<State>, mt: MainThread, step: Step, source: &str, error: ReadError) {
    with(app, step.run, |run| {
        run.key_refused |= matches!(error, ReadError::Refused);
    });
    read_over(app, mt, step, Some(error.message(source)));
}

fn step_over(app: &Rc<State>, mt: MainThread, step: Step) {
    let over = with(app, step.run, |run| {
        run.progress.try_finish_step(step.thing)
    });
    if over == Some(true) {
        tell(app, step.run);
        next(app, mt, step.run);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn progress_for(things: &[Thing], routes: usize) -> Progress {
        let mut progress = Progress::new("chrome".into(), things);
        progress.set_routes(routes, |_| 10);
        progress
    }

    #[test]
    fn partial_batch_failure_stays_landed_with_error_note() {
        let mut progress = progress_for(&[Thing::History], 1);
        progress.begin_step(Thing::History);
        progress.add_pending();
        progress.add_pending();
        progress.finish_batch(Thing::History, Ok(Landed::all(5)));
        progress.finish_batch(Thing::History, Err("write failed".into()));
        progress.finish_read(Thing::History, None);
        assert!(progress.try_finish_step(Thing::History));

        let item = &progress.view.things[0];
        assert_eq!(item.state, Stage::Landed);
        assert_eq!(item.done, 5);
        assert_eq!(item.note.as_deref(), Some("write failed"));
    }

    #[test]
    fn complete_batch_failure_marks_thing_failed() {
        let mut progress = progress_for(&[Thing::Cookies], 1);
        progress.begin_step(Thing::Cookies);
        progress.add_pending();
        progress.add_pending();
        progress.finish_batch(Thing::Cookies, Err("first error".into()));
        progress.finish_batch(Thing::Cookies, Err("second error".into()));
        progress.finish_read(Thing::Cookies, None);
        assert!(progress.try_finish_step(Thing::Cookies));

        let item = &progress.view.things[0];
        assert_eq!(item.state, Stage::Failed);
        assert_eq!(item.done, 0);
        assert_eq!(item.note.as_deref(), Some("first error"));
    }

    #[test]
    fn multiple_failed_batches_in_one_route_do_not_fail_multi_route_thing() {
        let mut progress = progress_for(&[Thing::History], 2);

        // Route 1 fails two batches and lands nothing.
        progress.begin_step(Thing::History);
        progress.add_pending();
        progress.add_pending();
        progress.finish_batch(Thing::History, Err("batch 1 failed".into()));
        progress.finish_batch(Thing::History, Err("batch 2 failed".into()));
        progress.finish_read(Thing::History, None);
        assert!(progress.try_finish_step(Thing::History));
        assert_eq!(progress.view.things[0].state, Stage::Flying);

        // Route 2 succeeds.
        progress.begin_step(Thing::History);
        progress.add_pending();
        progress.finish_batch(Thing::History, Ok(Landed::all(8)));
        progress.finish_read(Thing::History, None);
        assert!(progress.try_finish_step(Thing::History));

        let item = &progress.view.things[0];
        assert_eq!(item.state, Stage::Landed);
        assert_eq!(item.done, 8);
        assert_eq!(item.note.as_deref(), Some("batch 1 failed"));
    }

    #[test]
    fn all_routes_failing_marks_multi_route_thing_failed() {
        let mut progress = progress_for(&[Thing::Bookmarks], 2);

        progress.begin_step(Thing::Bookmarks);
        progress.finish_read(Thing::Bookmarks, Some("route 1 error".into()));
        assert!(progress.try_finish_step(Thing::Bookmarks));

        progress.begin_step(Thing::Bookmarks);
        progress.finish_read(Thing::Bookmarks, Some("route 2 error".into()));
        assert!(progress.try_finish_step(Thing::Bookmarks));

        let item = &progress.view.things[0];
        assert_eq!(item.state, Stage::Failed);
        assert_eq!(item.note.as_deref(), Some("route 1 error"));
    }

    #[test]
    fn accumulates_skipped_counts_across_routes_before_formatting_note() {
        let cases = [
            (Thing::Bookmarks, strings::import::notes::pinned_already(5)),
            (
                Thing::Spaces,
                strings::import::notes::spaces_there_already(5),
            ),
            (Thing::Extensions, strings::import::notes::not_in_store(5)),
            (Thing::Cookies, strings::import::notes::left_out(5)),
        ];

        for (thing, expected_note) in cases {
            let mut progress = progress_for(&[thing], 2);

            // Route 1 skips 2.
            progress.begin_step(thing);
            progress.record_landed(thing, 4);
            progress.record_skipped(thing, 2);
            progress.finish_read(thing, None);
            assert!(progress.try_finish_step(thing));
            assert_eq!(progress.view.things[0].note, None);

            // Route 2 skips 3: total 5 formatted once on completion.
            progress.begin_step(thing);
            progress.record_landed(thing, 3);
            progress.record_skipped(thing, 3);
            progress.finish_read(thing, None);
            assert!(progress.try_finish_step(thing));

            let item = &progress.view.things[0];
            assert_eq!(item.state, Stage::Landed);
            assert_eq!(item.done, 7);
            assert_eq!(item.note.as_deref(), Some(expected_note.as_str()));
        }
    }

    #[test]
    fn failure_note_takes_precedence_over_skipped_count() {
        let mut progress = progress_for(&[Thing::Bookmarks], 2);

        progress.begin_step(Thing::Bookmarks);
        progress.record_landed(Thing::Bookmarks, 4);
        progress.record_skipped(Thing::Bookmarks, 2);
        progress.finish_read(Thing::Bookmarks, None);
        assert!(progress.try_finish_step(Thing::Bookmarks));

        progress.begin_step(Thing::Bookmarks);
        progress.finish_read(Thing::Bookmarks, Some("profile gone".into()));
        assert!(progress.try_finish_step(Thing::Bookmarks));

        let item = &progress.view.things[0];
        assert_eq!(item.state, Stage::Landed);
        assert_eq!(item.note.as_deref(), Some("profile gone"));
    }

    #[test]
    fn a_run_that_stopped_counts_none_of_its_things() {
        let counted = |view: &RunState| -> Vec<String> {
            ends("chrome", view)
                .iter()
                .map(|event| event.tally().0)
                .collect()
        };
        let things = [Thing::History, Thing::Cookies];
        let mut progress = Progress::new("chrome".into(), &things);
        progress.view.things[0].state = Stage::Landed;
        progress.view.things[1].state = Stage::Failed;
        progress.view.finished = true;
        assert_eq!(
            counted(&progress.view),
            [
                "import_finished.finished.chrome",
                "import_thing.landed.history",
                "import_thing.failed.cookies",
            ]
        );
        progress.fail_all("why");
        assert_eq!(counted(&progress.view), ["import_finished.stopped.chrome"]);
    }
}
