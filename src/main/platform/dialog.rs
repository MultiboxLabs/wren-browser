// A question the app asks before it has a window to ask it in.

use super::current;

/// The button that quits, in the platform's word for it.
pub const QUIT_BUTTON: &str = current::dialog::QUIT_BUTTON;

/// Asks in a dialog of the system's, and waits for the answer: the index of
/// the button of `buttons` chosen. The first is the default, and Escape is the
/// last. None if the dialog could not show.
pub fn ask(title: &str, body: &str, buttons: &[&str]) -> Option<usize> {
    current::dialog::ask(title, body, buttons)
}
