// The downloads a window lists (WrenDownloads.h): Chromium downloads and
// decides; the app reads each download as the page draws it, finds one again
// by the ID the page has, and takes downloads off the list. A window lists
// two: the shelf's, Chrome's bubble's, and the Library's, the whole history.
// A window on the record lists those of every profile that is open, as the
// user's spaces are of any profile; one off the record lists only its own
// profile's. And the Library button's indicator while they run. Their
// thumbnails are in thumbnails.rs, and Chromium's bubble in shelf.rs. What a
// download's menu does is here too (`choose`).

pub mod shelf;
pub mod thumbnails;

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use wren::unstable_ui::UIText;
use wren::{
    Browser, Change, ChangeKind, Download, DownloadActions, DownloadFailure, DownloadIcon,
    DownloadInfo, DownloadState, DownloadStatus, DownloadWarning, Error, MainThread, NativeView,
    Profile, ProfileKind,
};

use crate::app::State;
use crate::features::clipboard;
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

/// A download, as the page draws it.
#[derive(Serialize, Clone, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "Download")]
pub struct Item {
    /// Wren's ID, a `u64`, which a JS number cannot hold.
    id: String,
    /// The ID of the profile it is of; off the record, its original's.
    profile: String,
    name: String,
    /// The file's kind, as the platform's file manager says it: "PDF
    /// document"; "" when it has none.
    kind: String,
    /// Where it came from, after redirects.
    url: String,
    status: Status,
    paused: bool,
    /// The bytes received so far, and the total; each 0 when not known.
    received: i64,
    total: i64,
    /// Chromium's estimate, of the time left, in whole seconds; null when it
    /// has none.
    seconds_left: Option<i64>,
    /// When it started, and when it ended, in milliseconds since the Unix
    /// epoch; `ended` is null until it has.
    started: u64,
    ended: Option<u64>,
    warning: Warning,
    /// Chrome's sentence for the warning; "" without one.
    warning_text: String,
    failure: Failure,
    /// Done, but the file has since been moved or deleted.
    file_removed: bool,
    /// What may be done to it now.
    actions: Vec<Action>,
}

impl Item {
    /// The page's ID for it.
    pub fn id(&self) -> &str {
        &self.id
    }
}

/// The Library button's indicator: Chromium's download button, as its
/// toolbar would show it.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "DownloadIndicator")]
pub struct Indicator {
    /// Downloads in progress, and their progress together, 0 to 100.
    in_progress: i32,
    percent: i32,
    /// The sizes of all of them are known; if not, the ring spins.
    percent_known: bool,
    /// A file is being scanned; the ring spins.
    scanning: bool,
}

/// How far a download has come.
#[derive(Serialize, Clone, Copy, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "DownloadStatus")]
pub enum Status {
    InProgress,
    Done,
    Cancelled,
    Failed,
}

/// What Chromium warns of a download.
#[derive(Serialize, Clone, Copy, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "DownloadWarning")]
pub enum Warning {
    None,
    Dangerous,
    Suspicious,
}

/// Why a download failed.
#[derive(Serialize, Clone, Copy, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "DownloadFailure")]
pub enum Failure {
    None,
    File,
    Network,
    Server,
    Blocked,
    Crash,
}

/// What may be done to a download, as Chrome's bubble offers it.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "DownloadAction")]
pub enum Action {
    Pause,
    Resume,
    Cancel,
    Open,
    ShowInFolder,
    OpenWhenDone,
    Keep,
    Discard,
    Retry,
}

impl Action {
    const ALL: [Action; 9] = [
        Action::Pause,
        Action::Resume,
        Action::Cancel,
        Action::Open,
        Action::ShowInFolder,
        Action::OpenWhenDone,
        Action::Keep,
        Action::Discard,
        Action::Retry,
    ];

    // As Chromium names it.
    fn wren(self) -> DownloadActions {
        match self {
            Action::Pause => DownloadActions::PAUSE,
            Action::Resume => DownloadActions::RESUME,
            Action::Cancel => DownloadActions::CANCEL,
            Action::Open => DownloadActions::OPEN,
            Action::ShowInFolder => DownloadActions::SHOW_IN_FINDER,
            Action::OpenWhenDone => DownloadActions::OPEN_WHEN_DONE,
            Action::Keep => DownloadActions::KEEP,
            Action::Discard => DownloadActions::DISCARD,
            Action::Retry => DownloadActions::RETRY,
        }
    }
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
            Some(item(state, info, &profile.original().id()))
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
                .map(move |info| item(app, info, &id))
        })
        .collect()
}

fn item(app: &State, info: DownloadInfo, profile: &str) -> Item {
    let download = info.id;
    let state = info.state;
    let name = info.file_name;
    Item {
        id: download.id().to_string(),
        profile: profile.to_owned(),
        kind: kind(app, &name),
        name,
        url: info.url,
        status: match state.status {
            DownloadStatus::InProgress => Status::InProgress,
            DownloadStatus::Done => Status::Done,
            DownloadStatus::Cancelled => Status::Cancelled,
            DownloadStatus::Failed => Status::Failed,
        },
        paused: state.paused,
        received: state.received_bytes,
        total: state.total_bytes,
        seconds_left: (state.seconds_left >= 0).then_some(state.seconds_left),
        started: u64::try_from(state.start_ms).unwrap_or(0),
        // Only one that is done has ended: Chromium keeps no time for one
        // cancelled or failed.
        ended: u64::try_from(state.end_ms).ok().filter(|ms| *ms > 0),
        warning: match state.warning {
            DownloadWarning::None => Warning::None,
            DownloadWarning::Dangerous => Warning::Dangerous,
            DownloadWarning::Suspicious => Warning::Suspicious,
        },
        warning_text: match state.warning {
            DownloadWarning::None => String::new(),
            _ => download.ui_text(UIText::Message),
        },
        failure: match state.failure {
            DownloadFailure::None => Failure::None,
            DownloadFailure::File => Failure::File,
            DownloadFailure::Network => Failure::Network,
            DownloadFailure::Server => Failure::Server,
            DownloadFailure::Blocked => Failure::Blocked,
            DownloadFailure::Crash => Failure::Crash,
        },
        file_removed: state.file_removed,
        actions: Action::ALL
            .into_iter()
            .filter(|action| state.actions.contains(action.wren()))
            .collect(),
    }
}

// The kind of a file named `name`, by its extension.
fn kind(state: &State, name: &str) -> String {
    let extension = Path::new(name)
        .extension()
        .map(|extension| extension.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    state
        .downloads
        .kinds
        .borrow_mut()
        .entry(extension)
        .or_insert_with(|| platform::file_kind(name).unwrap_or_default())
        .clone()
}
