// Download IPC view types and mapping from Chromium's `DownloadInfo` into the
// shape pages draw (`ipc/downloads.rs`).

use serde::{Deserialize, Serialize};
use ts_rs::TS;
use wren::unstable_ui::UIText;
use wren::{DownloadActions, DownloadFailure, DownloadInfo, DownloadStatus, DownloadWarning};

use crate::app::State;

/// A download, as the page draws it.
#[derive(Debug, Serialize, Clone, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "Download")]
pub struct Item {
    /// Wren's ID, a `u64`, which a JS number cannot hold.
    pub(super) id: String,
    /// The ID of the profile it is of; off the record, its original's.
    profile: String,
    name: String,
    /// The file's kind, as the platform's file manager says it: "PDF
    /// document"; "" when it has none.
    kind: String,
    /// Where it came from, after redirects.
    url: String,
    pub(super) status: Status,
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

    #[cfg(test)]
    pub(crate) fn test_item(id: &str, received: i64) -> Item {
        Item {
            id: id.into(),
            profile: "Default".into(),
            name: format!("{id}.bin"),
            kind: "Binary".into(),
            url: format!("https://example.test/{id}"),
            status: Status::InProgress,
            paused: false,
            received,
            total: 100,
            seconds_left: Some(10),
            started: 1_700_000_000_000,
            ended: None,
            warning: Warning::None,
            warning_text: String::new(),
            failure: Failure::None,
            file_removed: false,
            actions: Vec::new(),
        }
    }
}

/// The Library button's indicator: Chromium's download button, as its
/// toolbar would show it.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "DownloadIndicator")]
pub struct Indicator {
    /// Downloads in progress, and their progress together, 0 to 100.
    pub(super) in_progress: i32,
    pub(super) percent: i32,
    /// The sizes of all of them are known; if not, the ring spins.
    pub(super) percent_known: bool,
    /// A file is being scanned; the ring spins.
    pub(super) scanning: bool,
}

/// How far a download has come.
#[derive(Debug, Serialize, Clone, Copy, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "DownloadStatus")]
pub enum Status {
    InProgress,
    Done,
    Cancelled,
    Failed,
}

/// What Chromium warns of a download.
#[derive(Debug, Serialize, Clone, Copy, PartialEq, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "DownloadWarning")]
pub enum Warning {
    None,
    Dangerous,
    Suspicious,
}

/// Why a download failed.
#[derive(Debug, Serialize, Clone, Copy, PartialEq, TS)]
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
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, TS)]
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
    pub(super) fn wren(self) -> DownloadActions {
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

pub(super) fn item(app: &State, info: DownloadInfo, profile: &str) -> Item {
    let download = info.id;
    let state = info.state;
    let name = info.file_name;
    Item {
        id: download.id().to_string(),
        profile: profile.to_owned(),
        kind: super::kind(app, &name),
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
