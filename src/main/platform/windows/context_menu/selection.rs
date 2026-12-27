// Which of a panel's rows the pointer or the keyboard is on, and which submenu
// is open or about to be. It knows no window, only rows by their index among the
// panel's entries.

use super::entries::{Entry, Row, RowKind};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Selection {
    pub active: Option<usize>,
    /// The mouse went down on it, and is down still.
    pub pressed: Option<usize>,
    /// Its submenu is open.
    pub open: Option<usize>,
    /// Its submenu opens if the pointer stays on it.
    pub pending: Option<usize>,
}

/// What follows the pointer's coming to a row, or to none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Hover {
    /// Its submenu opens soon (`pending`).
    OpenSoon,
    /// The submenu open now closes.
    Close,
    /// What is open stays, and nothing else opens.
    Stay,
}

impl Selection {
    pub fn hover(&mut self, entries: &[Entry], row: Option<usize>) -> Hover {
        self.active = row;
        self.pending = None;
        match row {
            Some(index) if submenu(entries, index).is_some() => {
                if self.open == row {
                    return Hover::Stay;
                }
                self.pending = row;
                Hover::OpenSoon
            }
            Some(_) if self.open.is_some() => Hover::Close,
            _ => Hover::Stay,
        }
    }

    /// The pointer left the panel: the row of an open submenu stays active.
    pub fn leave(&mut self) {
        self.active = self.open;
        self.pressed = None;
        self.pending = None;
    }
}

/// The row at `index`, if it can be chosen.
pub(super) fn enabled(entries: &[Entry], index: usize) -> Option<&Row> {
    entries.get(index)?.row().filter(|row| row.enabled)
}

/// What the submenu of the row at `index` lists, if it can open.
pub(super) fn submenu(entries: &[Entry], index: usize) -> Option<&[Entry]> {
    match &enabled(entries, index)?.kind {
        RowKind::Submenu(items) if !items.is_empty() => Some(items),
        _ => None,
    }
}

pub(super) fn first(entries: &[Entry]) -> Option<usize> {
    (0..entries.len()).find(|&index| enabled(entries, index).is_some())
}

pub(super) fn last(entries: &[Entry]) -> Option<usize> {
    (0..entries.len()).rfind(|&index| enabled(entries, index).is_some())
}

/// The next row that can be chosen after `current`, and past the end, from the
/// start again.
pub(super) fn next(entries: &[Entry], current: Option<usize>) -> Option<usize> {
    let Some(current) = current else {
        return first(entries);
    };
    after(entries, current).find(|&index| enabled(entries, index).is_some())
}

/// `next`, the other way.
pub(super) fn previous(entries: &[Entry], current: Option<usize>) -> Option<usize> {
    let Some(current) = current else {
        return last(entries);
    };
    let len = entries.len();
    (1..=len)
        .map(|step| (current + len - step) % len)
        .find(|&index| enabled(entries, index).is_some())
}

/// The next row whose label starts with `letter`, in either case.
pub(super) fn starting_with(
    entries: &[Entry],
    current: Option<usize>,
    letter: char,
) -> Option<usize> {
    let before = current.unwrap_or(entries.len().saturating_sub(1));
    after(entries, before).find(|&index| {
        enabled(entries, index)
            .and_then(|row| row.label.chars().next())
            .is_some_and(|first| first.eq_ignore_ascii_case(&letter))
    })
}

// Every index once, from the one after `current` round to it.
fn after(entries: &[Entry], current: usize) -> impl Iterator<Item = usize> + use<> {
    let len = entries.len();
    (1..=len).map(move |step| (current + step) % len)
}

#[cfg(test)]
mod tests {
    use super::super::entries::Choice;
    use super::*;

    fn row(label: &str, enabled: bool, items: Option<Vec<Entry>>) -> Entry {
        Entry::Row(Row {
            label: label.into(),
            enabled,
            icon: None,
            kind: match items {
                Some(items) => RowKind::Submenu(items),
                None => RowKind::Command {
                    choice: Choice::App(label.into()),
                    mark: None,
                    shortcut: None,
                },
            },
        })
    }

    // 0 Copy, 1 a separator, 2 Cut (off), 3 More >, 4 close
    fn entries() -> Vec<Entry> {
        vec![
            row("Copy", true, None),
            Entry::Separator,
            row("Cut", false, None),
            row("More", true, Some(vec![row("Inside", true, None)])),
            row("close", true, None),
        ]
    }

    #[test]
    fn steps_over_what_cannot_be_chosen_and_round() {
        let entries = entries();
        assert_eq!((first(&entries), last(&entries)), (Some(0), Some(4)));
        assert_eq!(next(&entries, None), Some(0));
        assert_eq!(next(&entries, Some(0)), Some(3));
        assert_eq!(next(&entries, Some(4)), Some(0));
        assert_eq!(previous(&entries, None), Some(4));
        assert_eq!(previous(&entries, Some(3)), Some(0));
        assert_eq!(previous(&entries, Some(0)), Some(4));
        let off = [Entry::Separator, row("Off", false, None)];
        assert_eq!(next(&off, Some(1)), None);
        assert_eq!(next(&[], None), None);
    }

    #[test]
    fn a_letter_goes_to_each_row_that_starts_with_it() {
        let entries = entries();
        assert_eq!(starting_with(&entries, None, 'C'), Some(0));
        assert_eq!(starting_with(&entries, Some(0), 'C'), Some(4));
        assert_eq!(starting_with(&entries, Some(4), 'C'), Some(0));
        assert_eq!(starting_with(&entries, None, 'X'), None);
        assert_eq!(starting_with(&[], None, 'C'), None);
    }

    #[test]
    fn a_submenu_opens_and_closes_as_the_pointer_moves() {
        let entries = entries();
        let mut selection = Selection::default();
        assert_eq!(selection.hover(&entries, Some(3)), Hover::OpenSoon);
        assert_eq!(selection.pending, Some(3));
        // It opened, and the pointer moves within its row.
        selection.open = Some(3);
        assert_eq!(selection.hover(&entries, Some(3)), Hover::Stay);
        assert_eq!(selection.pending, None);
        // Over nothing it stays open, and over another row it closes.
        assert_eq!(selection.hover(&entries, None), Hover::Stay);
        assert_eq!(selection.hover(&entries, Some(0)), Hover::Close);
        assert_eq!(selection.active, Some(0));
        selection.leave();
        assert_eq!(selection.active, Some(3));
    }
}
