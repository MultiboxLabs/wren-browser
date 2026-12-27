// Pins to the sidebar's list: a pin's tab, a split's or a folder's tabs
// taken out of the pins and put in the list, and a split made of pins. A
// group that could not be kept as a folder goes back to the list here too.

use wren::TabGroupInfo;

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
            let mut made = Vec::new();
            let joined = (|| {
                let one = tabs::add_at(state, mt, browser, &first.url, index, group, true)?;
                made.push(one);
                let two = tabs::add_at(state, mt, browser, &second.url, index + 1, group, false)?;
                made.push(two);
                split_again(one, two, split_layout(layout), ratio)
            })();
            if let Err(error) = joined {
                let_go(state, browser, made);
                return Err(error.to_string());
            }
            made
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

/// A group as it is in the list, read before its tabs are pinned, to put it
/// back should one of them fail to be (`keep_group`).
pub(super) struct ListedGroup {
    group: TabGroup,
    pub info: TabGroupInfo,
    pub rows: Vec<ListRow>,
    // Its first tab's among the listed tabs.
    index: usize,
}

/// A row of a group: a tab, or a split's two in their order, with its layout
/// and ratio.
pub(super) struct ListRow {
    pub tabs: Vec<BrowserTab>,
    split: Option<(SplitLayout, f64)>,
}

impl ListedGroup {
    pub fn read(state: &State, browser: &Browser, group: TabGroup) -> Result<ListedGroup, Error> {
        let mut rows: Vec<ListRow> = Vec::new();
        for tab in tabs::in_group(browser, group) {
            // A split's second tab is in the row of its first.
            if rows.iter().any(|row| row.tabs.contains(&tab)) {
                continue;
            }
            let split = tabs::split_of(tab).and_then(|split| split.state().ok());
            rows.push(ListRow {
                tabs: tabs::with_split(tab),
                split: split.map(|split| (split.layout, split.ratio)),
            });
        }
        let first = rows.first().and_then(|row| row.tabs.first());
        let index = tabs::listed(state, browser)
            .iter()
            .position(|tab| Some(tab) == first)
            .unwrap_or(0);
        Ok(ListedGroup {
            group,
            info: group.info()?,
            rows,
            index,
        })
    }

    /// Takes the group's tabs back from the pins, to where they were, in
    /// their order and splits. A group that ended as its last tab left it is
    /// made again. A row that can't go back is left in the list.
    pub fn restore(&self, state: &State, mt: MainThread, browser: &Browser) {
        let mut home = self.group.browser().is_some().then_some(self.group);
        let mut at = self.index;
        for row in &self.rows {
            let open = row.tabs.iter().copied();
            let open: Vec<BrowserTab> = open.filter(|tab| tab.browser().is_some()).collect();
            match self.put_back(state, mt, browser, (&open, row.split), at, home) {
                Ok(group) => home = group,
                Err(error) => eprintln!("Wren could not put a tab back in its group: {error:?}"),
            }
            at += open.len();
        }
    }

    // Puts the `open` tabs of a row that left `home` back in it, at `at` of
    // the list, or, with none, in the group made again. Answers the group.
    fn put_back(
        &self,
        state: &State,
        mt: MainThread,
        browser: &Browser,
        (open, split): (&[BrowserTab], Option<(SplitLayout, f64)>),
        at: usize,
        home: Option<TabGroup>,
    ) -> Result<Option<TabGroup>, Error> {
        let Some(&first) = open.first() else {
            return Ok(home);
        };
        if home.is_some() && first.state()?.group == home {
            return Ok(home);
        }
        for tab in open {
            roles::release(state, *tab);
        }
        if let (Some((layout, ratio)), [first, second]) = (split, open) {
            split_again(*first, *second, layout, ratio)?;
        }
        match tabs::split_of(first) {
            Some(split) => tabs::move_split(state, mt, browser, split, at, home)?,
            None => tabs::move_tab(state, mt, browser, first, at, home)?,
        }
        if home.is_some() {
            return Ok(home);
        }
        let made = BrowserTab::group(mt, open)?;
        made.set_visuals(&self.info.title, self.info.color, self.info.collapsed)?;
        Ok(Some(made))
    }
}

/// Makes `first` and `second` a split of `layout` and `ratio`, unless they
/// are in one still.
pub(super) fn split_again(
    first: BrowserTab,
    second: BrowserTab,
    layout: SplitLayout,
    ratio: f64,
) -> Result<(), Error> {
    let split = tabs::split_of(first);
    if split.is_some() && split == tabs::split_of(second) {
        return Ok(());
    }
    first.split_with(second, layout)?.set_ratio(ratio, false)
}
