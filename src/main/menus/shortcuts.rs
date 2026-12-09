// The main menu's keys, Wren Runtime's shortcut list: Wren's own, by the IDs
// of its items, and Chrome's for the Chromium commands the menu shows, and
// for Close Find. An item shows the key of its action's first entry. A key
// runs its entry, which `App::shortcut` hears (app/commands.rs), and a click
// still reaches `App::menu_command`. The list is set with each main menu, as
// the spaces' items come and go with the spaces.

use wren::{
    BrowserType, ChromiumCommand, MainThread, MenuItem, Shortcut, ShortcutAction, ShortcutEvent,
    ShortcutModifiers as Held, ShortcutMoment,
};

use super::main_menu::*;
use crate::db::SpaceId;

/// New Mini Wren's key, ⌥⌘N, which works in any app too
/// (`mini_wren::take_key`).
pub fn mini_wren_key() -> Shortcut {
    key(NEW_MINI_WREN, "n", Held::PRIMARY | Held::ALT)
}

/// Sets the keys of `menu`, the main menu just set, whose Spaces menu lists
/// `spaces`. Of Chrome's keys, only those for the commands it shows and for
/// Close Find run, as before Wren Runtime had a list, and none that Wren
/// uses for its own.
pub(super) fn set_shortcuts(mt: MainThread, menu: &[MenuItem], spaces: &[(SpaceId, String)]) {
    let mut list = wren_keys(spaces);
    let mut kept = vec![ChromiumCommand::CloseFind];
    chromium_commands(menu, &mut kept);
    let chrome = mt.default_shortcuts().into_iter().filter(|entry| {
        matches!(entry.action, ShortcutAction::Chromium(command) if kept.contains(&command))
            && !list.iter().any(|own| same_key(own, entry))
    });
    list.extend(chrome.collect::<Vec<_>>());
    // Escape closes the active peek, but only once the page and Close Find
    // have left it: Close Find takes it after the page while a find is open,
    // and an entry after the text editing runs after those.
    list.push(Shortcut {
        moment: ShortcutMoment::AfterTextEditing,
        ..key(CLOSE_PEEK, "Escape", Held::empty())
    });
    if let Err(error) = mt.set_shortcuts(&list) {
        eprintln!("Wren took no shortcuts: {error:?}");
    }
}

/// Whether the key of `event`, an entry of the list's, goes on as if it had
/// none: to the page, or past it.
/// - Escape's entries are for a key in a tab's page alone. Wren's own pages
///   use Escape themselves, as to close the omnibox, so it ends no find and
///   closes no peek there.
/// - A key before the page waits for the page while a tab's page is in full
///   screen, or in an app's window, as Chrome lets a game have ⌘W there. The
///   page has it first, and its entry after the page runs if the page leaves
///   it (`kept_from_pages`).
pub fn passes_on(event: &ShortcutEvent) -> bool {
    let escape = match &event.action {
        ShortcutAction::Chromium(command) => *command == ChromiumCommand::CloseFind,
        ShortcutAction::App(id) => id == CLOSE_PEEK,
    };
    if escape && event.tab.is_none() {
        return true;
    }
    event.moment == ShortcutMoment::BeforePage
        && event.browser.as_ref().is_some_and(|browser| {
            browser.fullscreen_tab().is_some()
                || matches!(
                    browser.browser_type(),
                    BrowserType::App | BrowserType::AppPopup
                )
        })
}

// Wren's keys, for its own items and for Chromium's it gives other keys than
// Chrome's, an action's first the one its item shows. Each runs after the
// page, so a page that uses the key keeps it, but those Chrome keeps from
// pages (`kept_from_pages`).
fn wren_keys(spaces: &[(SpaceId, String)]) -> Vec<Shortcut> {
    let kept = [
        key(NEW_WINDOW, "n", Held::PRIMARY),
        key(NEW_INCOGNITO_WINDOW, "n", Held::PRIMARY | Held::SHIFT),
        key(NEW_TAB, "t", Held::PRIMARY),
        key(CLOSE_TAB, "w", Held::PRIMARY),
        key(CLOSE_WINDOW, "w", Held::PRIMARY | Held::SHIFT),
    ];
    let mut keys: Vec<Shortcut> = kept.into_iter().flat_map(kept_from_pages).collect();
    keys.extend([
        mini_wren_key(),
        key(OPEN_LOCATION, "l", Held::PRIMARY),
        key(OPEN_AS_TAB, "o", Held::PRIMARY),
        key(COPY_URL, "c", Held::PRIMARY | Held::SHIFT),
        key(TOGGLE_SIDEBAR, "s", Held::PRIMARY),
        key(TOGGLE_ADDRESS_BAR, "d", Held::PRIMARY | Held::SHIFT),
        key(BACK, "[", Held::PRIMARY),
        // Chrome's other key for Back, which Wren's Back takes, as
        // Chromium's can't return to the tab's opener. After a text field's
        // editing, so the field keeps it to move the caret, and never in
        // the app's own views.
        // TODO: the mouse's back button, swiping and a page's own menu still
        // run Chromium's Back, which does nothing in a tab with no history.
        // Have them reach `tabs::back::go_back` once Wren Runtime hands the
        // app Chromium's Back when a tab can't go back.
        Shortcut {
            moment: ShortcutMoment::AfterTextEditing,
            ..key(BACK, "ArrowLeft", Held::PRIMARY)
        },
        key(DUPLICATE_TAB, "d", Held::ALT | Held::SHIFT),
        key(MOVE_TAB_UP, "ArrowUp", Held::PRIMARY | Held::ALT),
        key(MOVE_TAB_DOWN, "ArrowDown", Held::PRIMARY | Held::ALT),
        key(SHOW_DOWNLOADS, "l", Held::PRIMARY | Held::ALT),
        key(SHOW_SETTINGS, ",", Held::PRIMARY),
        // Chrome's ⌘S is Wren's sidebar.
        Shortcut::new(
            "s",
            Held::PRIMARY | Held::SHIFT,
            ShortcutAction::Chromium(ChromiumCommand::SavePage),
        ),
    ]);
    // ⌃1 to ⌃9, for the first nine spaces.
    keys.extend(
        spaces
            .iter()
            .take(9)
            .zip(1..)
            .map(|((id, _), number)| key(&space_item(*id), &number.to_string(), Held::CONTROL)),
    );
    // ⌘1 to ⌘9, which no item shows: they open the key window's favourites
    // in their order, or select their tabs, in place of Chrome's, which
    // select its tabs.
    keys.extend((1..=9).map(|number| {
        key(
            &format!("{FAVORITE}{number}"),
            &number.to_string(),
            Held::PRIMARY,
        )
    }));
    keys
}

// `entry` before the page, as Chrome keeps the keys that open and close its
// tabs and windows from pages, and after it too, for when a page has it
// first (`passes_on`).
fn kept_from_pages(entry: Shortcut) -> [Shortcut; 2] {
    let at = |moment| Shortcut {
        moment,
        ..entry.clone()
    };
    [
        at(ShortcutMoment::BeforePage),
        at(ShortcutMoment::AfterPage),
    ]
}

// An entry for the app's item `id`, at the moment Chrome would choose.
fn key(id: &str, key: &str, held: Held) -> Shortcut {
    Shortcut::new(key, held, ShortcutAction::App(id.into()))
}

// Adds the Chromium commands of `items` and their submenus to `commands`.
fn chromium_commands(items: &[MenuItem], commands: &mut Vec<ChromiumCommand>) {
    for item in items {
        match item {
            MenuItem::Submenu { items, .. } => chromium_commands(items, commands),
            MenuItem::Chromium { command, .. } => commands.push(*command),
            _ => {}
        }
    }
}

// Whether two entries are for the same key. An upper-case letter is the
// letter with Shift.
fn same_key(a: &Shortcut, b: &Shortcut) -> bool {
    pressed(a) == pressed(b)
}

fn pressed(entry: &Shortcut) -> (String, Held) {
    let mut chars = entry.key.chars();
    match (chars.next(), chars.next()) {
        (Some(letter), None) if letter.is_ascii_uppercase() => (
            letter.to_ascii_lowercase().to_string(),
            entry.modifiers | Held::SHIFT,
        ),
        _ => (entry.key.clone(), entry.modifiers),
    }
}
