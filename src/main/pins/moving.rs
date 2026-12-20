// Moving a pin among the pins, or to another space or profile's favourites,
// and its tab after it.

use super::*;

/// Moves pin `id` to `target` of the window on `place`, at `index` (None:
/// last), with all in it if it is a folder. Each pin that goes to a space's
/// pins of its profile, from the favourites or another space, keeps its tab
/// in each window that has that space's Browser, moved there from another
/// space if it is in one, and is closed in the Browsers of the other spaces,
/// which no longer show it. One that goes to another profile has its tabs
/// closed everywhere, and arrives unopened.
pub fn move_pin(
    state: &State,
    place: &Place,
    id: PinId,
    target: PinTarget,
    index: Option<usize>,
) -> Result<(), String> {
    let to = target.resolve(state, place)?;
    let crosses = goes_to_another_profile(state, place, id)?;
    let moved = state.db.move_pin(id, &to, index)?;
    for pin in &moved {
        open::moved(state, *pin);
    }
    if crosses {
        // No tab can go to another profile.
        close_where(state, &moved, |_, _| true);
    } else if let PinPlace::Space { space, .. } = to {
        for window in state.windows.all() {
            let Some(target) = window.browser_of(&Place::Space(space)) else {
                continue;
            };
            for pin in &moved {
                if let Err(error) = bring(state, &target, *pin, false) {
                    eprintln!("Wren could not keep a pin's tab as it went to a space: {error}");
                }
            }
        }
        close_where(state, &moved, |window, browser| {
            window.space_of(browser) != Some(space)
        });
    }
    crate::ipc::broadcast_pins(state);
    Ok(())
}

/// Moves pin `id` one place up (`by` -1) or down (1) among those beside
/// it, in the favourites, its space's pins or its folder, as Move Tab Up and
/// Move Tab Down do for its tab in the window on `place`. At either end it
/// stays.
pub fn move_by(state: &State, place: &Place, id: PinId, by: isize) -> Result<(), String> {
    let (at, index) = state.db.pin_place(id)?.ok_or("That pin is gone.")?;
    let count = siblings(state, &at)?.len();
    let Some(to) = index.checked_add_signed(by).filter(|to| *to < count) else {
        return Ok(());
    };
    let target = match at {
        PinPlace::Favorites { .. } => PinTarget::Favorites,
        PinPlace::Space { parent, .. } => PinTarget::Space { parent },
    };
    // Its neighbour's index among them all is, among the others that
    // `move_pin` counts, the place on the neighbour's far side.
    move_pin(state, place, id, target, Some(to))
}

/// Whether pin `id` goes to another profile as it moves to the window on
/// `place`, which its tabs can't follow it to.
pub fn goes_to_another_profile(state: &State, place: &Place, id: PinId) -> Result<bool, String> {
    let (profile, _, _) = state.db.pin(id)?.ok_or("That pin is gone.")?;
    Ok(profile_of(state, place)?.as_deref() != Some(profile.as_str()))
}

// Brings pin `id` to the top of the pins of `place`'s space if the window
// doesn't show it, from another space of any profile, so that it lands in
// the list there as one of the space's own.
pub(super) fn come_here(state: &State, place: &Place, id: PinId) -> Result<(), String> {
    let (profile, space, _) = state.db.pin(id)?.ok_or("That pin is gone.")?;
    if shows(state, place, &profile, space)? {
        return Ok(());
    }
    move_pin(state, place, id, PinTarget::Space { parent: None }, Some(0))
}
