// Onboarding shares its window and default browser calls with Settings
// and its import calls with wren://migrate. Only onboarding.finish belongs
// to this page alone (src/renderer/ipc/onboarding.ts).

use std::rc::Rc;

use wren::MainThread;

use super::default_browser;
use super::migrate::handle_migrate_in;
use super::page::PageRef;
use super::window::handle_page_window;
use crate::app::State;
use crate::onboarding;
use crate::onboarding::Choices;
use crate::platform::PageWindow;

pub fn handle_onboarding(window: &Rc<PageWindow>, state: &Rc<State>, mt: MainThread) {
    let page = handle_page_window(window, state, mt);
    let web_view = &window.web_view;

    // The browsers to bring things over from, what each has, and the run
    // that brings them, as on wren://migrate.
    handle_migrate_in(web_view, state, mt);

    default_browser::handle(web_view, mt);

    // The user is done, with what they chose: the window closes, and the
    // app starts.
    let _ = web_view.handle("onboarding.finish", move |choices: Choices| {
        onboarding::finish(&page.app()?, mt, choices);
        Ok::<(), String>(())
    });
}
