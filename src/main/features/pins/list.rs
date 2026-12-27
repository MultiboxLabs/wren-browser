// Pins to the sidebar's list: a pin's tab, a split's or a folder's tabs
// taken out of the pins and put in the list, and a split made of pins.

use super::*;

/// Makes pin `id` an ordinary tab at `index` of the list, in `group`,
/// removes the pin, and returns its tabs in the list, in order. Works in any
/// window (including profile and off-the-record windows) without moving the
/// pin into the destination's pins first: if the pin is open in `browser`'s
/// window in the same profile, its tab moves directly into `browser` and is
/// unpinned (a split's two still a split); otherwise it opens directly at
/// `(index, group)`. Its tabs in other windows close when the pin is removed.
pub fn to_list(
    state: &State,
    mt: MainThread,
    browser: &Browser,
    place: &Place,
    id: PinId,
    index: usize,
    group: Option<TabGroup>,
) -> Result<Vec<BrowserTab>, String> {
    let pin = pin_row(state, id)?;
    if matches!(pin.kind, PinKind::Folder { .. }) {
        return Err(FOLDER_IS_NO_TAB.into());
    }
    if !goes_to_another_profile(state, place, id)? {
        bring(state, browser, id, false)?;
    }
    let open = open::opening(state, browser, id).map_or_else(Vec::new, |opening| opening.tabs());
    let listed = match (pin.kind, open.as_slice()) {
        (PinKind::Tab(_), [tab]) => {
            roles::release(state, *tab);
            tabs::move_tab(state, mt, browser, *tab, index, group)
                .map_err(|error| error.to_string())?;
            vec![*tab]
        }
        (PinKind::Tab(page), _) => {
            vec![
                tabs::add_at(state, mt, browser, &page.url, index, group, true)
                    .map_err(|error| error.to_string())?,
            ]
        }
        (PinKind::Split { .. }, [first, second]) => {
            // Out of their split as they are unpinned, as Chromium ends a
            // split one side of which is unpinned alone.
            let (layout, ratio) = unsplit(*first)?;
            roles::release(state, *first);
            roles::release(state, *second);
            let split = first
                .split_with(*second, layout)
                .map_err(|error| error.to_string())?;
            split
                .set_ratio(ratio, false)
                .map_err(|error| error.to_string())?;
            tabs::move_split(state, mt, browser, split, index, group)
                .map_err(|error| error.to_string())?;
            vec![*first, *second]
        }
        (
            PinKind::Split {
                first,
                second,
                layout,
                ratio,
            },
            _,
        ) => {
            let one = tabs::add_at(state, mt, browser, &first.url, index, group, true);
            let two = tabs::add_at(state, mt, browser, &second.url, index + 1, group, false);
            let (one, two) = (
                one.map_err(|error| error.to_string())?,
                two.map_err(|error| error.to_string())?,
            );
            one.split_with(two, split_layout(layout))
                .and_then(|split| split.set_ratio(ratio, false))
                .map_err(|error| error.to_string())?;
            vec![one, two]
        }
        (PinKind::Folder { .. }, _) => return Err(FOLDER_IS_NO_TAB.into()),
    };
    // Its tabs here are the list's now, and those elsewhere close with it.
    remove(state, id)?;
    Ok(listed)
}

/// Makes tab pin `id` an ordinary tab of the list in a split with `tab`, a
/// tab of the list alone, the pin's page in `half` of it, and removes the
/// pin, as the pin dropped on half of the tab's row, or on an edge of its
/// page, does: it goes where it is dropped. It lands as `to_list` puts it,
/// beside `tab`.
pub fn split_in_list(
    state: &State,
    mt: MainThread,
    browser: &Browser,
    place: &Place,
    id: PinId,
    tab: BrowserTab,
    half: tabs::SplitHalf,
) -> Result<(), String> {
    let now = tab.state().map_err(|error| error.to_string())?;
    if now.split.is_some() {
        return Err("A pin makes a split only with a tab alone.".into());
    }
    let index = tabs::listed(state, browser)
        .iter()
        .position(|each| *each == tab);
    let index = index.ok_or("That tab is not in the list.")?;
    let own = tab_pin_to_list(state, mt, browser, place, id, index, now.group)?;
    let (first, second) = half.order(own, tab);
    tabs::split(first, second, half.layout).map_err(|error| error.to_string())
}

/// Makes tab pin `target` a split pin with the page of tab pin `id`, in
/// `half` of it, and removes `id`, as `id` dropped on half of `target`'s
/// row, or on an edge of its page, does: it goes where it is dropped, and
/// `target` keeps its place and name. `id` comes to the list first, from
/// any space (`to_list`), and `target` takes its tab from there
/// (`split_with`).
pub fn split_pins(
    state: &State,
    mt: MainThread,
    browser: &Browser,
    place: &Place,
    id: PinId,
    target: PinId,
    half: tabs::SplitHalf,
) -> Result<(), String> {
    if id == target {
        return Err("A pin makes no split with itself.".into());
    }
    if !matches!(pin_for(state, place, target)?.kind, PinKind::Tab(_)) {
        return Err("Only a tab pin makes a split.".into());
    }
    let own = tab_pin_to_list(state, mt, browser, place, id, 0, None)?;
    split_with(state, browser, place, target, own, half, &HashMap::new())
}

// Makes tab pin `id` an ordinary tab at `index` of the list, in `group`, as
// `to_list` does, and returns it, for a split to be made with it. Any other
// pin stays where it is.
fn tab_pin_to_list(
    state: &State,
    mt: MainThread,
    browser: &Browser,
    place: &Place,
    id: PinId,
    index: usize,
    group: Option<TabGroup>,
) -> Result<BrowserTab, String> {
    if !matches!(pin_row(state, id)?.kind, PinKind::Tab(_)) {
        return Err("Only a tab pin makes a split.".into());
    }
    match to_list(state, mt, browser, place, id, index, group)?[..] {
        [tab] => Ok(tab),
        _ => Err("The pin did not come to the list as one tab.".into()),
    }
}
