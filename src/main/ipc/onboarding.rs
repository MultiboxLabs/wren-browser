// Onboarding shares its window and default browser calls with Settings
// and its import calls with wren://migrate. Only `onboarding.finish` belongs
// to this page alone.

use std::rc::Rc;

use wren::MainThread;

use super::contract::{contract, on};
use super::default_browser;
use super::migrate::handle_migrate_in;
use super::page::PageRef;
use super::window::handle_page_window;
use crate::app::State;
use crate::features::onboarding;
use crate::features::onboarding::Choices;
use crate::platform::PageWindow;

contract! {
    /// The user is done, with what they chose: the window closes, and the app
    /// starts.
    call Finish = "onboarding.finish" { choices: Choices } -> ();
}

pub fn handle_onboarding(window: &Rc<PageWindow>, state: &Rc<State>, mt: MainThread) {
    let page = handle_page_window(window, state, mt);
    let web_view = &window.web_view;

    // The browsers to bring things over from, what each has, and the run
    // that brings them, as on wren://migrate.
    handle_migrate_in(web_view, state, mt);

    default_browser::handle(web_view, &page, mt);

    on(web_view, &page, move |page, finish: Finish| {
        onboarding::finish(&page.app()?, mt, finish.choices);
        Ok(())
    });
}
