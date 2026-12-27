// The pins of the extensions brought over: each is pinned in Wren as it is
// in the source's profile it came from. Those it pinned are pinned in its
// order, after those Wren pins already, and the others unpinned, though an
// earlier run pinned them. Chromium gives a new extension its action a
// moment after it installs, and refuses to pin it until then, so a pin it
// refuses waits for the profile's next change to its extensions (`retry`),
// which reports the action.

use std::cell::RefCell;
use std::collections::HashMap;

use wren::{Error, Profile};

use crate::app::State;

/// How many retries an enabled extension gets to expose its action before Wren
/// assumes it has none (for example, a theme or content-script-only extension)
/// and moves on to the remaining pins. Proposed Wren Runtime API: expose
/// `has_action: bool` on `WrenExtensionInfo` so Wren does not need to guess.
const MAX_RETRIES: u8 = 5;

#[derive(Clone, Debug, PartialEq, Eq)]
struct PendingPin {
    id: String,
    pin: bool,
    retries_left: u8,
}

/// The pins still to make or undo, in order, by the ID of the profile
/// they're in.
#[derive(Default)]
pub(crate) struct Waiting(RefCell<HashMap<String, Vec<PendingPin>>>);

/// Pins each extension of `pins` in `profile` as the source did: each by
/// its ID, with its place among the source's pins, or none if the source
/// did not pin it.
pub fn pin(state: &State, profile: &Profile, mut pins: Vec<(String, Option<usize>)>) {
    // Those it did not pin first, then its pins in their order.
    pins.sort_by_key(|(_, place)| *place);
    let pinned = profile
        .extensions()
        .map(|list| list.pinned_ids)
        .unwrap_or_default();
    let changes = pins
        .into_iter()
        .map(|(id, place)| (id, place.is_some()))
        .filter(|(id, pin)| pinned.contains(id) != *pin)
        .map(|(id, pin)| PendingPin {
            id,
            pin,
            retries_left: MAX_RETRIES,
        });
    state
        .import
        .extension_pins
        .0
        .borrow_mut()
        .entry(profile.id())
        .or_default()
        .extend(changes);
    retry(state, profile);
}

/// Makes the pins waiting in `profile` that Chromium now allows.
pub fn retry(state: &State, profile: &Profile) {
    let id = profile.id();
    let Some(pins) = state.import.extension_pins.0.borrow_mut().remove(&id) else {
        return;
    };
    let left = pin_in_order(profile, pins);
    if !left.is_empty() {
        state.import.extension_pins.0.borrow_mut().insert(id, left);
    }
}

// Pins or unpins each in turn, and answers those left from the first
// Chromium refused for now, so that the order holds.
fn pin_in_order(profile: &Profile, pins: Vec<PendingPin>) -> Vec<PendingPin> {
    pin_in_order_with(
        pins,
        |id, pin| profile.set_extension_pinned(id, pin),
        |id| {
            profile.extensions().is_ok_and(|list| {
                list.extensions
                    .iter()
                    .any(|extension| extension.id == id && extension.state.enabled)
            })
        },
    )
}

fn pin_in_order_with(
    mut pins: Vec<PendingPin>,
    mut set_pinned: impl FnMut(&str, bool) -> Result<(), Error>,
    mut is_enabled: impl FnMut(&str) -> bool,
) -> Vec<PendingPin> {
    for index in 0..pins.len() {
        let result = set_pinned(&pins[index].id, pins[index].pin);
        match result {
            // An extension that is on but refused has no action yet; wait for
            // a bounded number of retries so an actionless extension cannot
            // block the remaining pins forever.
            Err(Error::NotAllowed) if is_enabled(&pins[index].id) => {
                if pins[index].retries_left > 0 {
                    pins[index].retries_left -= 1;
                    return pins.split_off(index);
                }
            }
            Err(Error::Closed) => return Vec::new(),
            // Done, or never can be: turned off, or not installed.
            _ => {}
        }
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pending(id: &str, pin: bool) -> PendingPin {
        PendingPin {
            id: id.into(),
            pin,
            retries_left: MAX_RETRIES,
        }
    }

    #[test]
    fn preserves_order_while_waiting_for_action_to_appear() {
        let mut pinned = Vec::new();
        let queue = vec![pending("a", true), pending("b", true)];

        let left = pin_in_order_with(
            queue,
            |id, pin| {
                if id == "a" {
                    return Err(Error::NotAllowed);
                }
                pinned.push((id.to_owned(), pin));
                Ok(())
            },
            |_| true,
        );
        assert!(pinned.is_empty());
        assert_eq!(left.len(), 2);
        assert_eq!(left[0].retries_left, MAX_RETRIES - 1);

        let left = pin_in_order_with(
            left,
            |id, pin| {
                pinned.push((id.to_owned(), pin));
                Ok(())
            },
            |_| true,
        );
        assert!(left.is_empty());
        assert_eq!(pinned, vec![("a".into(), true), ("b".into(), true)]);
    }

    #[test]
    fn skips_actionless_enabled_extension_after_max_retries() {
        let mut pinned = Vec::new();
        let mut left = vec![
            pending("theme", true),
            pending("b", true),
            pending("c", true),
        ];

        for _ in 0..=MAX_RETRIES {
            left = pin_in_order_with(
                left,
                |id, pin| {
                    if id == "theme" {
                        return Err(Error::NotAllowed);
                    }
                    pinned.push((id.to_owned(), pin));
                    Ok(())
                },
                |_| true,
            );
        }

        assert!(left.is_empty());
        assert_eq!(pinned, vec![("b".into(), true), ("c".into(), true)]);
    }

    #[test]
    fn skips_disabled_extension_and_clears_on_closed_profile() {
        let mut pinned = Vec::new();
        let left = pin_in_order_with(
            vec![pending("disabled", true), pending("ok", true)],
            |id, pin| {
                if id == "disabled" {
                    return Err(Error::NotAllowed);
                }
                pinned.push((id.to_owned(), pin));
                Ok(())
            },
            |id| id != "disabled",
        );
        assert!(left.is_empty());
        assert_eq!(pinned, vec![("ok".into(), true)]);

        let left = pin_in_order_with(
            vec![pending("a", true), pending("b", true)],
            |_, _| Err(Error::Closed),
            |_| true,
        );
        assert!(left.is_empty());
    }
}
