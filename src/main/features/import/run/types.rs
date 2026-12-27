// The types a migration run exchanges with wren://migrate and onboarding
// (ipc/migrate.rs). Kept here with exact serde and ts-rs attributes so the
// generated renderer IPC contract stays stable.

use std::rc::Rc;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::super::land::profiles::Landing;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, Hash, TS)]
#[serde(rename_all = "lowercase")]
pub enum Thing {
    Spaces,
    Bookmarks,
    History,
    Cookies,
    Extensions,
}

/// What the user chose to bring over.
#[derive(Debug, Deserialize, TS)]
#[ts(rename = "MigratePlan")]
pub struct Plan {
    pub source: String,
    pub profiles: Vec<PlanProfile>,
    pub things: Vec<Thing>,
    /// The extensions chosen, by ID.
    pub extensions: Vec<String>,
}

/// A source's profile the user chose, and where it lands.
#[derive(Debug, Deserialize, TS)]
pub struct PlanProfile {
    pub id: String,
    pub landing: Landing,
}

/// Where one thing of a run is.
#[derive(Clone, Copy, Debug, Serialize, PartialEq, TS)]
#[serde(rename_all = "lowercase")]
#[ts(rename = "MigrateStage")]
pub enum Stage {
    Waiting,
    Flying,
    Landed,
    Failed,
}

/// How far one thing has come.
#[derive(Clone, Debug, Serialize, TS)]
pub struct ThingProgress {
    pub thing: Thing,
    pub state: Stage,
    pub done: usize,
    pub total: usize,
    /// What the user should know: why it failed, or what was left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub note: Option<String>,
}

/// The run, as the page shows it: one at a time, kept by the app, not the
/// page.
#[derive(Clone, Debug, Serialize, TS)]
#[ts(rename = "MigrateRun")]
pub struct RunState {
    pub source: String,
    pub things: Vec<ThingProgress>,
    /// Every thing has landed or failed.
    pub finished: bool,
    /// It stopped before bringing anything: the source could not be read,
    /// or a profile could not be opened or made.
    pub stopped: bool,
}

/// Told of every change to the run, after the open migrate pages are.
pub type Watch = Rc<dyn Fn(&RunState)>;
