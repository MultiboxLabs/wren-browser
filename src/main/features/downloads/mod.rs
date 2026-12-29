// The downloads a window lists (WrenDownloads.h): Chromium downloads and
// decides; the app reads each download as the page draws it, finds one again
// by the ID the page has, and takes downloads off the list. A window lists
// two: the shelf's, Chrome's bubble's, and the Library's, the whole history.
// A window on the record lists those of every profile that is open, as the
// user's spaces are of any profile; one off the record lists only its own
// profile's. And the Library button's indicator while they run. Their view
// types are in item.rs, thumbnails in thumbnails.rs, and Chromium's bubble in
// shelf.rs. What a download's menu does is here too (`choose`).

mod item;
pub mod shelf;
pub mod thumbnails;

pub use item::{Action, Indicator, Item, Status};

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;

use wren::{
    Browser, Change, ChangeKind, Download, DownloadActions, DownloadIcon, DownloadInfo,
    DownloadState, DownloadStatus, Error, MainThread, NativeView, Profile, ProfileKind,
};

use crate::app::State;
use crate::features::clipboard;
use crate::features::windows::BrowserWindow;
use crate::menus::download as menu;
use crate::platform;

/// What `downloads/` keeps between calls: cached file kinds by extension,
/// file thumbnails / type icons (thumbnails.rs), and the shelf that shows for
/// Chromium's bubble (shelf.rs).
#[derive(Default)]
pub struct Downloads {
    // Each kind of file, by its name's extension.
    kinds: RefCell<HashMap<String, String>>,
    pub(crate) thumbnails: thumbnails::Thumbnails,
    pub(crate) shelf: shelf::Shelf,
}

/// Whether `change` is to downloads `browser`'s window lists: to its lists,
/// or to one download's progress or state.
pub fn is_listed_change(change: &Change, browser: &Browser) -> bool {
    matches!(change.kind, ChangeKind::Downloads | ChangeKind::Download)
        && change
            .profile
            .as_ref()
            .is_some_and(|changed| lists(browser, &changed.id()))
}

/// The downloads the shelf of `browser`'s window lists, Chrome's bubble's
/// (the last 24 hours, at most 30), each profile's in Chromium's order: in
/// progress first, then paused, then the rest, newest first.
pub fn list(state: &State, browser: &Browser) -> Vec<Item> {
    items(state, browser, Profile::downloads)
}

/// The downloads the Library of `browser`'s window lists: each profile's
/// whole history, as chrome://downloads has it, newest first.
pub fn history(state: &State, browser: &Browser) -> Vec<Item> {
    items(state, browser, Profile::download_history)
}

/// Has Chromium look whether the files of the finished downloads `browser`'s
/// window lists are still there, as it doesn't watch them. Returns at once:
/// each found gone comes as a change to its download. A profile that fails
/// doesn't keep the rest from being checked.
pub fn check_files(browser: &Browser) -> Result<(), Error> {
    listed(browser)
        .iter()
        .map(Profile::check_download_files)
        .fold(Ok(()), Result::and)
}

/// Of `changed`, each download with its own Profile, those `browser`'s
/// window lists, as it lists them; not one Chromium no longer has.
pub fn items_of<'a>(
    state: &State,
    browser: &Browser,
    changed: impl IntoIterator<Item = (&'a Download, &'a Profile)>,
) -> Vec<Item> {
    changed
        .into_iter()
        .filter(|(_, profile)| lists(browser, &profile.id()))
        .filter_map(|(download, profile)| {
            let info = download.info().ok()?;
            Some(item::item(state, info, &profile.original().id()))
        })
        .collect()
}

/// The download with the page's ID, among those `browser`'s window lists.
/// The history has the bubble's too.
pub fn find(browser: &Browser, id: &str) -> Result<Download, String> {
    let id: u64 = id.parse().map_err(|_| "That is no download's ID.")?;
    listed(browser)
        .iter()
        .flat_map(|profile| profile.download_history().unwrap_or_default())
        .find(|info| info.id.id() == id)
        .map(|info| info.id)
        .ok_or_else(|| "There is no such download.".into())
}

/// Whether `browser`'s window lists the downloads of the profile with the ID
/// `profile`, and so changes to them.
pub fn lists(browser: &Browser, profile: &str) -> bool {
    listed(browser).iter().any(|listed| {
        // Off the record, its list has its original's too.
        listed.id() == profile || listed.original().id() == profile
    })
}

/// Does `action` to the download, as Chrome's bubble does.
pub fn perform(download: Download, action: Action) -> Result<(), Error> {
    download.perform(action.wren())
}

/// Whether the download may be taken off the list: it is over, done,
/// cancelled or failed, and policy lets it, as `chrome://downloads` has it.
pub fn removable(state: &DownloadState) -> bool {
    state.actions.contains(DownloadActions::REMOVE)
}

/// The indicator for `browser`'s window; None while no download runs.
pub fn indicator(browser: &Browser) -> Option<Indicator> {
    let state = browser.download_button_state().ok()?;
    let scanning = state.icon == DownloadIcon::Scanning;
    (state.in_progress > 0 || scanning).then_some(Indicator {
        in_progress: state.in_progress,
        percent: state.percent,
        percent_known: state.percent_known,
        scanning,
    })
}

/// Whether `window` has a Library to receive download history updates.
pub fn shows_history(window: &BrowserWindow) -> bool {
    !window.is_mini_wren()
}

/// Pairs each newly started download ID with `window`'s pointer position when
/// `window` should show start animations (an active tabbed window with a
/// Library button). Returns empty for Mini Wrens or inactive windows.
pub fn started_notifications(
    window: &BrowserWindow,
    started: Vec<String>,
) -> Vec<(String, Option<(f64, f64)>)> {
    if window.is_mini_wren() || !window.page.is_active() {
        return Vec::new();
    }
    let at = window.page.pointer();
    started.into_iter().map(|id| (id, at)).collect()
}

/// The IDs of the downloads in `now` that have started since `before`: in
/// progress, and not among them.
pub fn started(before: &[Item], now: &[Item]) -> Vec<String> {
    now.iter()
        .filter(|item| {
            item.status == Status::InProgress && !before.iter().any(|old| old.id == item.id)
        })
        .map(|item| item.id.clone())
        .collect()
}

/// Where `info`'s file is, once it is done and unless it has been moved or
/// deleted since.
pub fn file(info: &DownloadInfo) -> Option<&str> {
    (info.state.status == DownloadStatus::Done && !info.state.file_removed)
        .then_some(info.path.as_str())
}

/// Drags the download's file out of `view`, which the pointer is pressed in,
/// to another app. `done` runs once the drag is over, or at once with why
/// there is nothing to drag.
pub fn drag(download: Download, view: NativeView, done: impl FnOnce(Result<(), String>) + 'static) {
    let info = match download.info() {
        Ok(info) => info,
        Err(error) => return done(Err(error.to_string())),
    };
    match file(&info).filter(|path| Path::new(path).exists()) {
        Some(path) => platform::drag_file(view, path, || done(Ok(()))),
        None => done(Err("The download has no file.".into())),
    }
}

/// Takes the download off the list, and out of the history. The file stays.
pub fn remove(download: Download) -> Result<(), Error> {
    download.perform(DownloadActions::REMOVE)
}

/// Does what was chosen of `info`'s menu (menus/download.rs), which
/// listed it as `info.state` had it.
pub fn choose(info: &DownloadInfo, chosen: &str) -> Result<(), Error> {
    match chosen {
        menu::OPEN => info.id.perform(DownloadActions::OPEN),
        menu::SHOW => info.id.perform(DownloadActions::SHOW_IN_FINDER),
        menu::OPEN_WHEN_DONE => info.id.perform(DownloadActions::OPEN_WHEN_DONE),
        menu::COPY_LINK => clipboard::copy_link(&info.url, None, info.state.off_the_record),
        menu::REMOVE => remove(info.id),
        _ => Ok(()),
    }
}

// The profiles whose downloads `browser`'s window lists: off the record, its
// own; on it, every persistent profile that is open, its own first.
fn listed(browser: &Browser) -> Vec<Profile> {
    let Some(own) = browser.profile() else {
        return Vec::new();
    };
    if own.kind() != ProfileKind::Persistent {
        return vec![own];
    }
    let mut listed = vec![own];
    let open = MainThread::get()
        .map(MainThread::browsers)
        .unwrap_or_default();
    for profile in open.iter().filter_map(Browser::profile) {
        let profile = profile.original();
        if profile.kind() == ProfileKind::Persistent
            && !listed.iter().any(|known| known.id() == profile.id())
        {
            listed.push(profile);
        }
    }
    listed
}

// The downloads `read` gives of each profile `browser`'s window lists, each
// tagged with its profile, leaving out one Chromium no longer has.
fn items(
    app: &State,
    browser: &Browser,
    read: fn(&Profile) -> Result<Vec<DownloadInfo>, Error>,
) -> Vec<Item> {
    listed(browser)
        .iter()
        .flat_map(|profile| {
            let id = profile.original().id();
            read(profile)
                .unwrap_or_default()
                .into_iter()
                .map(move |info| item::item(app, info, &id))
        })
        .collect()
}

// A file name's lowercase extension, or "" if it has none.
pub(super) fn extension_of(name: &str) -> String {
    Path::new(name)
        .extension()
        .map(|extension| extension.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

// The kind of a file named `name`, by its extension.
pub(super) fn kind(state: &State, name: &str) -> String {
    let extension = extension_of(name);
    if let Some(known) = state.downloads.kinds.borrow().get(&extension) {
        return known.clone();
    }
    let kind = platform::file_kind(name).unwrap_or_default();
    state
        .downloads
        .kinds
        .borrow_mut()
        .insert(extension, kind.clone());
    kind
}

#[cfg(test)]
mod tests {
    use super::extension_of;

    #[test]
    fn extension_of_normalises_case_and_handles_missing_extension() {
        assert_eq!(extension_of("Report.PDF"), "pdf");
        assert_eq!(extension_of("archive.tar.GZ"), "gz");
        assert_eq!(extension_of("README"), "");
        assert_eq!(extension_of(".hidden"), "");
    }
}
