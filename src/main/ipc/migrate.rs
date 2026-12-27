// The calls that bring the user's things over from another browser, which
// two pages make alike (`handle_calls`): wren://migrate, whose come through
// Wren Components (extensions/bridge.rs) as it is a page in a tab
// (`handle_migrate`), and onboarding's window, whose come as any web view's
// (`handle_migrate_in`). Only where each page is, and how it starts a run,
// differ. What they list is import/listing.rs's, and the run
// import/run.rs's.

use std::rc::Rc;

use wren::{MainThread, WebView};

use super::contract::{self, Answer, RelayedCall, WebViewCall, contract};
use crate::app::{State, strings};
use crate::features::extensions::bridge::Here;
use crate::features::import::listing::{self, Context, ListedSource, ListedSurvey};
use crate::features::import::run::{self, Plan, RunState};
use crate::features::onboarding;
use crate::pages::{MIGRATE, Page};
use crate::platform;

contract! {
    transport: webview + relay(&crate::pages::MIGRATE);
    /// Where the page is.
    call GetContext = "migrate.context" {} -> Context;
    /// The browsers installed that have a real profile, or whose profiles
    /// macOS keeps from Wren, by name.
    call GetSources = "migrate.sources" {} -> Vec<ListedSource>;
    /// What one of a source's profiles has.
    call SurveyProfile = "migrate.survey" { source: String, profile: String } -> ListedSurvey;
    /// Starts bringing it over; it fails while another run is going.
    call StartRun = "migrate.start" { plan: Plan } -> RunState;
    /// The run going or last finished, if there is one.
    call GetRun = "migrate.run" {} -> Option<RunState>;
    /// The run moved on.
    event Progress = "migrate.progress" (RunState);
    /// Opens the system's settings where the user lets Wren read what macOS
    /// keeps from it.
    call OpenAccessSettings = "migrate.openAccessSettings" {} -> ();
}

/// What carries a page's calls to the app.
trait Link {
    /// Answers the page's call with `handler`, given where it comes from.
    fn on<C: WebViewCall + RelayedCall>(&self, handler: impl Fn(Here, C, Answer<C>) + 'static);
}

/// A page in a tab, through Wren Components.
struct TabPage<'a> {
    state: &'a State,
    page: &'static Page,
}

impl Link for TabPage<'_> {
    fn on<C: WebViewCall + RelayedCall>(&self, handler: impl Fn(Here, C, Answer<C>) + 'static) {
        contract::on_later_in_tab(self.state, self.page, handler);
    }
}

/// A window of the app's own, in no profile of the user's.
impl Link for &WebView {
    fn on<C: WebViewCall + RelayedCall>(&self, handler: impl Fn(Here, C, Answer<C>) + 'static) {
        contract::on_later(self, &(), move |(), call, answer| {
            handler(Here::default(), call, answer);
        });
    }
}

/// wren://migrate's calls. A run lands `Landing::This` in the profile the
/// page's tab is in.
pub fn handle_migrate(mt: MainThread, state: &Rc<State>) {
    let weak = Rc::downgrade(state);
    handle_calls(
        TabPage {
            state,
            page: &MIGRATE,
        },
        state,
        mt,
        move |here, plan| {
            if here.incognito {
                return Err(strings::import::errors::INCOGNITO.into());
            }
            let state = weak.upgrade().ok_or(strings::import::errors::CLOSING)?;
            let this = here.profile.ok_or(strings::import::errors::PROFILE_GONE)?;
            run::start(&state, Some(this), plan, None)
        },
    );
}

/// Onboarding's calls. Its run lands each profile in a new one, and its
/// progress comes to the window (`onboarding::import`).
pub fn handle_migrate_in(web_view: &WebView, state: &Rc<State>, mt: MainThread) {
    let weak = Rc::downgrade(state);
    handle_calls(web_view, state, mt, move |_, plan| {
        let state = weak.upgrade().ok_or(strings::import::errors::CLOSING)?;
        onboarding::import(&state, mt, plan)
    });
}

/// Tells the open wren://migrate pages how the run is going.
pub fn send_migrate_progress(state: &State, run: &RunState) {
    contract::send_in_tabs::<Progress>(state, &MIGRATE, run);
}

/// Tells onboarding's window how the run it started is going.
pub fn send_migrate_progress_in(web_view: &WebView, run: &RunState) {
    contract::send::<Progress>(web_view, run);
}

// Every call, through `link`, with `start` to start a run.
fn handle_calls(
    link: impl Link,
    state: &Rc<State>,
    mt: MainThread,
    start: impl Fn(Here, Plan) -> Result<RunState, String> + 'static,
) {
    link.on(move |here, _: GetContext, answer| {
        answer.give(Ok(listing::context(
            mt,
            here.profile.as_ref(),
            here.incognito,
        )));
    });

    let weak = Rc::downgrade(state);
    link.on(move |here, _: GetSources, answer| {
        let Some(state) = weak.upgrade() else {
            return answer.give(Err(strings::import::errors::CLOSING.into()));
        };
        let here = here.profile.map(|profile| profile.id());
        listing::sources(&state, mt, here, |listed| answer.give(Ok(listed)));
    });

    let weak = Rc::downgrade(state);
    link.on(move |_, of: SurveyProfile, answer| {
        let Some(state) = weak.upgrade() else {
            return answer.give(Err(strings::import::errors::CLOSING.into()));
        };
        listing::survey(&state, &of.source, of.profile, |found| answer.give(found));
    });

    link.on(move |here, of: StartRun, answer| answer.give(start(here, of.plan)));

    let weak = Rc::downgrade(state);
    link.on(move |_, _: GetRun, answer| {
        let Some(state) = weak.upgrade() else {
            return answer.give(Err(strings::import::errors::CLOSING.into()));
        };
        answer.give(Ok(run::current(&state)));
    });

    link.on(|_, _: OpenAccessSettings, answer| {
        platform::macos_open_full_disk_access();
        answer.give(Ok(()));
    });
}
