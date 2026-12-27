// Warn Before Quitting: Chromium decides when ⌘Q warns (Chrome's setting is
// on), and the app asks in the page of the window used last (ipc/quit.rs,
// components/window/quit-dialog.tsx) in place of Chromium's "Hold ⌘Q to Quit"
// (`App::quit_prompt`). The quit waits for the page's answer. ⌘Q again while
// it asks quits, as Chrome's warning does on a second press, and hides it.

use std::cell::RefCell;
use std::rc::Rc;

use serde::Deserialize;
use ts_rs::TS;
use wren::{MainThread, PopoverAnswer, QuitPrompt, QuitWarningState};

use crate::app::State;
use crate::features::commands;
use crate::features::tabs::input;
use crate::features::windows::{Kind, WindowId};
use crate::ipc;
use crate::platform;

/// Reads the OS Warn Before Quitting state, or `None` on platforms without it.
pub fn setting(mt: MainThread) -> Option<QuitWarningState> {
    platform::HAS_QUIT_WARNING.then(|| mt.quit_warning())
}

/// Turns Warn Before Quitting on or off. A no-op on platforms without it.
pub fn set_enabled(mt: MainThread, on: bool) -> Result<(), String> {
    if !platform::HAS_QUIT_WARNING {
        return Ok(());
    }
    mt.set_quit_warning(on).map_err(|error| error.to_string())
}

/// Toggles Warn Before Quitting from the main menu.
pub fn toggle(mt: MainThread) {
    let Some(current) = setting(mt) else {
        return;
    };
    if let Err(error) = set_enabled(mt, !current.on) {
        eprintln!("Wren could not change Warn Before Quitting: {error}");
    }
}

/// Reacts to `ChangeKind::QuitWarning`: keeps the main menu and Settings in
/// sync on platforms that support Warn Before Quitting.
pub fn changed(state: &State, mt: MainThread) {
    if !platform::HAS_QUIT_WARNING {
        return;
    }
    commands::update_main_menu(state, mt);
    ipc::send_quit_warning(state, mt);
}

/// The warning a window's page shows, if one does.
#[derive(Default)]
pub struct QuitWarning(RefCell<Option<Open>>);

// The prompt open, and the window whose page asks it.
struct Open {
    prompt: QuitPrompt,
    window: WindowId,
}

/// The user's answer.
#[derive(Clone, Copy, PartialEq, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "QuitAnswer")]
pub enum Answer {
    Quit,
    /// Quit, and never warn again.
    Always,
    Cancel,
}

/// Whose warning it is, for `App::quit_prompt`: the page of the window used
/// last asks, a Mini Wren's too, once Chromium's call is over. The window
/// asking comes to the front, as it is behind another while that one, such
/// as Settings, is in use. With no window open there is nothing to lose, and
/// nowhere to ask: it quits.
pub fn ask(state: &Rc<State>, mt: MainThread, prompt: &QuitPrompt) -> PopoverAnswer {
    if prompt.again {
        // The quit goes on, and Wren closes the prompt: the page's dialog
        // goes too, so none is left asking should a page hold the quit back.
        if let Some(Open { window: id, .. }) = state.quit_warning.0.take() {
            let state = Rc::downgrade(state);
            mt.later(move |_| {
                let Some(state) = state.upgrade() else { return };
                if let Some(window) = state.windows.get(id) {
                    ipc::send_hide_quit(&window);
                }
            });
        }
        return PopoverAnswer::None;
    }
    let Some(window) = state
        .windows
        .last_used_matching(Kind::Any, |window| !window.is_closing())
    else {
        return PopoverAnswer::None;
    };
    let previous = state.quit_warning.0.borrow_mut().replace(Open {
        prompt: prompt.clone(),
        window: window.id,
    });
    if let Some(prev) = previous {
        let state = Rc::downgrade(state);
        let prev_id = prev.window;
        let hide_prev = prev_id != window.id;
        // `Wren_AnswerQuitPrompt` refuses calls inside Chromium's quit_prompt
        // callback, so the replaced prompt is answered once this call returns.
        mt.later(move |_| {
            let _ = prev.prompt.answer(false);
            if hide_prev
                && let Some(state) = state.upgrade()
                && let Some(window) = state.windows.get(prev_id)
            {
                ipc::send_hide_quit(&window);
            }
        });
    }
    let state = Rc::downgrade(state);
    let id = window.id;
    mt.later(move |mt| {
        let Some(state) = state.upgrade() else { return };
        if !asks(&state, id) {
            return;
        }
        let Some(window) = state.windows.get(id) else {
            // It went in the meantime: the quit goes on without asking.
            return answer_open(&state, true);
        };
        // The dialog takes the keyboard, for Return and Escape, in a window
        // the user can see.
        window.page.bring_forward();
        let _ = window.page.web_view.focus();
        ipc::send_show_quit(&window, !mt.quit_warning().managed);
    });
    PopoverAnswer::App
}

/// A window closing while its page asks: the quit goes on, as it would with
/// no window to ask in.
pub fn window_closing(state: &State, id: WindowId) {
    if asks(state, id) {
        answer_open(state, true);
    }
}

/// Gives the quit the answer of window `id`'s page. Fails if it asks nothing.
pub fn answer(state: &State, mt: MainThread, id: WindowId, answer: Answer) -> Result<(), String> {
    let window = state.windows.get(id).ok_or("The window is closing.")?;
    if !asks(state, id) {
        return Err("The window asks nothing.".into());
    }
    // The quit goes on even if the warning stays: the dialog is gone either
    // way.
    if answer == Answer::Always
        && let Err(error) = set_enabled(mt, false)
    {
        eprintln!("Wren could not turn off Warn Before Quitting: {error}");
    }
    let quit = answer != Answer::Cancel;
    if !quit && let Some(browser) = window.browser() {
        input::give_back_keyboard(state, &browser);
    }
    answer_open(state, quit);
    Ok(())
}

// Whether window `id`'s page asks the prompt open.
fn asks(state: &State, id: WindowId) -> bool {
    state
        .quit_warning
        .0
        .borrow()
        .as_ref()
        .is_some_and(|open| open.window == id)
}

// Answers the prompt open, if there is one, and forgets it.
fn answer_open(state: &State, quit: bool) {
    let open = state.quit_warning.0.borrow_mut().take();
    if let Some(open) = open {
        let _ = open.prompt.answer(quit);
    }
}
