// What a key does while a menu is open. The menu never takes the keyboard from
// the page, so the keys come from a hook (hooks.rs), and none reach the page.

use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, VIRTUAL_KEY, VK_CONTROL, VK_DOWN, VK_END, VK_ESCAPE, VK_HOME, VK_LEFT, VK_MENU,
    VK_RETURN, VK_RIGHT, VK_SPACE, VK_TAB, VK_UP,
};

use super::entries::{Choice, Entry, RowKind};
use super::{popup, selection, session};

/// What a key does to the innermost panel.
#[derive(Clone, Debug, PartialEq)]
enum Action {
    Nothing,
    Select(usize),
    OpenSubmenu(usize),
    CloseSubmenu,
    Choose(Choice),
    Dismiss,
}

/// Runs the key pressed. Answers whether a menu is open, which takes every key,
/// so that none that edits, and no shortcut, gets to the page behind it.
pub(super) fn pressed(key: VIRTUAL_KEY) -> bool {
    let is_down = |key: VIRTUAL_KEY| unsafe { GetKeyState(i32::from(key.0)) } < 0;
    let held = is_down(VK_CONTROL) || is_down(VK_MENU);
    let asked = session::with(|session| {
        let depth = session.panels.len().checked_sub(1)?;
        let panel = &session.panels[depth];
        let action = action(key, held, &panel.entries, panel.selection.active, depth > 0);
        Some((depth, action))
    });
    let Some((depth, action)) = asked.flatten() else {
        return false;
    };
    match action {
        Action::Nothing => {}
        Action::Select(index) => {
            session::with(|session| {
                session.keyboard_focus = true;
                session.panels[depth].select(index);
            });
        }
        Action::OpenSubmenu(index) => session::open_submenu(depth, index, true),
        Action::CloseSubmenu => {
            session::close_submenus(depth - 1);
            session::with(|session| {
                session.keyboard_focus = true;
                popup::invalidate(session.panels[depth - 1].popup.hwnd);
            });
        }
        Action::Choose(choice) => session::finish(Some(choice)),
        Action::Dismiss => session::finish(None),
    }
    true
}

// `held`: Ctrl or Alt is. `active`: the active row of `entries`. `inside`: the
// panel is a submenu's.
fn action(
    key: VIRTUAL_KEY,
    held: bool,
    entries: &[Entry],
    active: Option<usize>,
    inside: bool,
) -> Action {
    let select = |row: Option<usize>| row.map_or(Action::Nothing, Action::Select);
    let submenu = active.filter(|&index| selection::submenu(entries, index).is_some());
    match key {
        VK_ESCAPE | VK_LEFT if inside => Action::CloseSubmenu,
        VK_ESCAPE | VK_MENU | VK_TAB => Action::Dismiss,
        VK_DOWN => select(selection::next(entries, active)),
        VK_UP => select(selection::previous(entries, active)),
        VK_HOME => select(selection::first(entries)),
        VK_END => select(selection::last(entries)),
        VK_RIGHT => submenu.map_or(Action::Nothing, Action::OpenSubmenu),
        VK_RETURN | VK_SPACE => {
            let row = active.and_then(|index| selection::enabled(entries, index));
            match row.map(|row| &row.kind) {
                Some(RowKind::Command { choice, .. }) => Action::Choose(choice.clone()),
                _ => submenu.map_or(Action::Nothing, Action::OpenSubmenu),
            }
        }
        // A letter or a digit, whose keys are their characters.
        VIRTUAL_KEY(code @ (0x30..=0x39 | 0x41..=0x5A)) if !held => select(
            selection::starting_with(entries, active, char::from(code as u8)),
        ),
        _ => Action::Nothing,
    }
}

#[cfg(test)]
mod tests {
    use windows::Win32::UI::Input::KeyboardAndMouse::{VK_C, VK_DELETE};

    use super::super::entries::Row;
    use super::*;

    fn row(label: &str, kind: RowKind) -> Entry {
        Entry::Row(Row {
            label: label.into(),
            enabled: true,
            icon: None,
            kind,
        })
    }

    fn command(label: &str) -> Entry {
        row(
            label,
            RowKind::Command {
                choice: Choice::App(label.into()),
                mark: None,
                shortcut: None,
            },
        )
    }

    // 0 Copy, 1 More >
    fn entries() -> Vec<Entry> {
        let more = RowKind::Submenu(vec![command("Inside")]);
        vec![command("Copy"), row("More", more)]
    }

    #[test]
    fn enter_and_space_choose_a_command_or_open_a_submenu() {
        let entries = entries();
        for key in [VK_RETURN, VK_SPACE] {
            let on = |active| action(key, false, &entries, active, false);
            assert_eq!(on(None), Action::Nothing);
            assert_eq!(on(Some(0)), Action::Choose(Choice::App("Copy".into())));
            assert_eq!(on(Some(1)), Action::OpenSubmenu(1));
        }
    }

    #[test]
    fn the_arrows_and_escape_go_in_and_out_of_submenus() {
        let entries = entries();
        let on = |key, active, inside| action(key, false, &entries, active, inside);
        assert_eq!(on(VK_RIGHT, Some(1), false), Action::OpenSubmenu(1));
        assert_eq!(on(VK_RIGHT, Some(0), false), Action::Nothing);
        assert_eq!(on(VK_LEFT, Some(0), false), Action::Nothing);
        for key in [VK_LEFT, VK_ESCAPE] {
            assert_eq!(on(key, None, true), Action::CloseSubmenu);
        }
        assert_eq!(on(VK_ESCAPE, None, false), Action::Dismiss);
        for key in [VK_MENU, VK_TAB] {
            assert_eq!(on(key, None, true), Action::Dismiss);
        }
    }

    #[test]
    fn a_letter_selects_unless_it_is_a_shortcut() {
        let entries = entries();
        let on = |key, held| action(key, held, &entries, None, false);
        assert_eq!(on(VK_C, false), Action::Select(0));
        assert_eq!(on(VK_C, true), Action::Nothing);
        assert_eq!(on(VK_DELETE, false), Action::Nothing);
    }
}
