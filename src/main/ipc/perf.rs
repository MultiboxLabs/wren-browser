// The calls of a run a script drives (perf.rs): what the run is, what the page
// reports, and what no call of the page's does outside one, which each take
// only in a run.

use std::rc::Rc;

use serde::Deserialize;
use ts_rs::TS;
use wren::{BrowserTab, ChromiumCommand, MainThread, RequestedBounds, ShortcutModifiers, WebView};

use super::browser::tab;
use super::contract::{contract, on, on_later, send};
use super::items::{MenuChoice, MenuOf, choose, menu_of};
use super::page::PageRef;
use super::sidebar::Hovered;
use super::{WindowRef, with_browser, with_window};
use crate::app::State;
use crate::features::peeks;
use crate::features::shortcuts::SwitcherStep;
use crate::features::tab_switcher;
use crate::features::tabs;
use crate::features::tabs::roles::{self, Role};
use crate::testing::{self as perf, Counts, PageCounts, RunData};

contract! {
    /// The run's settings; null outside one.
    call GetConfig = "perf.config" {} -> Option<RunData>;
    /// Adds a line to the run's output.
    call Report = "perf.report" { entry: RunData } -> ();
    /// Puts the window at `frame`. Only in a run, and the Settings window's
    /// page calls it too.
    call PutAt = "perf.place" { frame: ScreenFrame } -> ();
    /// Answers at once, to time the channel by.
    call Ping = "perf.ping" {} -> ();
    /// What the page has been sent since the last call, which starts the
    /// counts again.
    call TakeCounts = "perf.counts" {} -> Counts;
    /// Puts tabs of the window's list in a new group, as the tab's menu does,
    /// which no drag can. Only in a run.
    call GroupTabs = "perf.group" { tabs: Vec<i32> } -> ();
    /// What an item's menu holds, without showing it: its items' labels, with
    /// " | " for each line between them, a disabled one in brackets, and a
    /// submenu's label followed by ">". Only in a run.
    call ReadMenu = "perf.menu" { of: MenuOf } -> String;
    /// Does what the item of a label would, chosen from an item's menu
    /// (`items.menu`). Fails for a label the menu has not, or has disabled.
    /// Only in a run.
    call ChooseItem = "perf.choose" { of: MenuOf, label: String } -> MenuChoice;
    /// Reopens what the window's space closed last, as Reopen Closed Tab does,
    /// which no call of the page's does. Only in a run.
    call ReopenClosedTab = "perf.reopenClosedTab" {} -> ();
    /// Moves the tab in front one place up (-1) or down (1), as Move Tab Up and
    /// Move Tab Down do, which no call of the page's does. Only in a run.
    call MoveTab = "perf.moveTab" { by: isize } -> ();
    /// The addresses of the window's tabs that are closing for a pin that has
    /// gone, which no sidebar draws until they have. Only in a run.
    call GetLeaving = "perf.leaving" {} -> Vec<String>;
    /// Tells the page the pointer is over the sidebar or the window's left
    /// edge, or not, as the app does as it moves. Only in a run.
    call Hover = "perf.hover" { over: bool } -> ();
    /// Opens Chromium's find bar on the active tab, as Edit ▸ Find (⌘F) does.
    /// Only in a run.
    call OpenFind = "perf.openFind" {} -> ();
    /// Opens `url` in a peek in front of tab `behind`, as Development's Open
    /// Peek Tab does. Only in a run.
    call OpenPeek = "perf.openPeek" { behind: i32, url: String } -> ();
    /// Opens the tab switcher or moves it on, as ⌃Tab does with Control held.
    /// Only in a run.
    call StepTabSwitcher = "perf.stepTabSwitcher" {} -> ();
    /// Ends the run: the app quits.
    call Done = "perf.done" {} -> ();
}

/// A place on the screens, as `RequestedBounds` counts it: on macOS in points,
/// from the bottom left of the main display.
#[derive(Deserialize, TS)]
pub struct ScreenFrame {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

/// The calls of a run that the Settings window's page makes too, as one of
/// the website's screenshots shows it.
pub(super) fn handle_page(web_view: &WebView, page: &impl PageRef) {
    on(web_view, page, |page, _: GetConfig| {
        let state = page.app()?;
        Ok(state.perf.as_ref().map(|perf| RunData(perf.config.clone())))
    });

    on(web_view, page, |page, report: Report| {
        let state = page.app()?;
        let perf = state.perf.as_ref().ok_or(NO_RUN)?;
        perf.record(&report.entry.0)
            .map_err(|error| error.to_string())
    });

    // A screenshot's place (scripts/shots.ts).
    on(web_view, page, |page, at: PutAt| {
        in_run(&*page.app()?)?;
        let frame = at.frame;
        page.with_page(|page| {
            page.restore_frame(RequestedBounds {
                origin: Some((frame.x, frame.y)),
                width: frame.width,
                height: frame.height,
            });
            Ok(())
        })
    });
}

pub fn handle(web_view: &WebView, window: &WindowRef, mt: MainThread) {
    handle_page(web_view, window);

    on(web_view, window, |_, _: Ping| Ok(()));

    on(web_view, window, |page, _: TakeCounts| {
        with_window(page, |window| {
            let counts = window.perf_counts.as_ref();
            counts.map(PageCounts::take).ok_or_else(|| NO_RUN.into())
        })
    });

    // The run that checks the sidebar's drags makes its groups with it, as no
    // drag makes one.
    on(web_view, window, move |page, group: GroupTabs| {
        run(page)?;
        with_browser(page, |_, browser| {
            let grouped: Vec<_> = group
                .tabs
                .iter()
                .filter_map(|id| BrowserTab::from_id(mt, *id))
                .collect();
            tabs::new_group(mt, browser, &grouped)
                .map(drop)
                .map_err(|error| error.to_string())
        })
    });

    // The run that checks the sidebar's drags brings a pin's closed tab back
    // with it.
    on(web_view, window, |page, _: ReopenClosedTab| {
        run(page)?;
        with_browser(page, |_, browser| {
            browser
                .reopen_closed_tab()
                .map_err(|error| error.to_string())
        })
    });

    on(web_view, window, move |page, moved: MoveTab| {
        let state = run(page)?;
        with_browser(page, |window, browser| {
            let tab = browser.active_tab().ok_or("No tab is in front.")?;
            let place = window.place_of(browser).ok_or("The window is closing.")?;
            tabs::move_by(&state, mt, &place, browser, tab, moved.by)
        })
    });

    // The run that checks the sidebar's drags waits for none (`Role::Leaving`),
    // as one that stayed would be a tab open and hidden.
    on(web_view, window, |page, _: GetLeaving| {
        let state = run(page)?;
        with_window(page, |window| {
            Ok(window
                .browsers()
                .iter()
                .flat_map(tabs::all)
                .filter(|tab| roles::of(&state, *tab) == Role::Leaving)
                .map(BrowserTab::url)
                .collect())
        })
    });

    on(web_view, window, move |page, read: ReadMenu| {
        let (_, items) = menu_of(&*run(page)?, mt, page.id, &read.of)?;
        Ok(perf::menu_text(&items))
    });

    on_later(web_view, window, move |page, chosen: ChooseItem, answer| {
        let found = run(page).and_then(|state| {
            let (subject, items) = menu_of(&state, mt, page.id, &chosen.of)?;
            let id =
                perf::item_labelled(&items, &chosen.label).ok_or("The menu has no such item.")?;
            Ok((state, subject, id))
        });
        match found {
            Ok((state, subject, id)) => {
                choose(&state, mt, subject, Some(id), |choice| {
                    answer.give(Ok(choice))
                });
            }
            Err(error) => answer.give(Err(error)),
        }
    });

    // As `check_sidebar_hover` does. The performance run brings the floating
    // sidebar out and sends it away by it, with no pointer to move.
    on(web_view, window, |page, hover: Hover| {
        run(page)?;
        with_window(page, |window| {
            send::<Hovered>(&window.page.web_view, &hover.over);
            Ok(())
        })
    });

    on(web_view, window, |page, _: OpenFind| {
        run(page)?;
        with_browser(page, |_, browser| {
            browser
                .run_chromium_command(ChromiumCommand::Find)
                .map_err(|error| error.to_string())
        })
    });

    on(web_view, window, move |page, open: OpenPeek| {
        let state = run(page)?;
        with_browser(page, |_, browser| {
            peeks::open(&state, browser, tab(mt, browser, open.behind)?, &open.url)
        })
    });

    on(web_view, window, |page, _: StepTabSwitcher| {
        let state = run(page)?;
        tab_switcher::step(&state, SwitcherStep::Forward, ShortcutModifiers::CONTROL)
            .then_some(())
            .ok_or_else(|| "The window has no tab switcher now.".to_string())
    });

    // Once the call is answered.
    on(web_view, window, move |page, _: Done| {
        run(page)?;
        mt.later(|mt| mt.quit());
        Ok(())
    });
}

const NO_RUN: &str = "There is no performance run.";

// The app's state during a run, which alone takes the calls that are only
// a run's.
fn run(window: &WindowRef) -> Result<Rc<State>, String> {
    let state = window.state()?;
    in_run(&state)?;
    Ok(state)
}

fn in_run(state: &State) -> Result<(), String> {
    match state.perf {
        Some(_) => Ok(()),
        None => Err(NO_RUN.into()),
    }
}
