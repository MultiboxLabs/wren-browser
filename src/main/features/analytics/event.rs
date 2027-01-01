// What analytics counts: each event, by its name, with what it carries. None
// is sent by itself: each adds to a count (`tally`), and the counts go to
// PostHog in the usage report (report.rs). A property is a number or one of the
// app's own names, never text from a page or the user; a setting's value is
// the app's. A crash of the app is no count, but an event of its own
// (`app_crashed`, analytics/mod.rs). An event marked "page" is one only a
// window's page knows of, which it records with `analytics.record`
// (ipc/analytics.rs).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;
use wren::{SuggestionKind, TabCrash};

use crate::features::import::run::Thing;

#[derive(Debug, Serialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum Event {
    /// A window's page crashed, and was reloaded.
    PageCrashed {
        page: UiPage,
    },
    /// A tab's page crashed.
    TabCrashed {
        reason: Crash,
    },

    /// A check for updates failed, as it does offline, or a download did.
    UpdateFailed {
        stage: UpdateStage,
    },
    /// A backup took the place of a damaged database. A run without the
    /// database can't be counted, as it can't read whether the user shares
    /// usage data.
    DatabaseRestored,

    // The first run.
    OnboardingFinished,
    /// An import from another browser, `source` by its ID (import/sources.rs),
    /// is over.
    ImportFinished {
        source: &'static str,
        end: ImportEnd,
    },
    /// One thing of an import that went on to its end, from every profile
    /// chosen.
    ImportThing {
        thing: Thing,
        end: ThingEnd,
    },

    // Wren's own features.
    /// The user made a space.
    SpaceCreated,
    SpaceDeleted,
    /// A window was brought to another space.
    SpaceSwitched,
    /// A space's name, icon or theme was changed: one event for each.
    SpaceCustomized {
        field: SpaceField,
    },
    /// A link or a page opened a peek.
    PeekOpened,
    /// The user opened a Mini Wren. One a page opened as a popup is not
    /// counted.
    MiniWrenOpened {
        on: MiniWrenOn,
    },
    /// The user made a group of tabs.
    TabGroupCreated,
    /// Wren put a video in Picture in Picture as its page went out of sight.
    AutoPipEntered,
    /// The user gave a command another key, or none.
    ShortcutChanged,
    /// Tabs left unused long enough were archived (Archive Tabs After).
    TabsArchived {
        count: usize,
    },
    /// Tabs were unloaded.
    TabsUnloaded {
        count: usize,
        by: UnloadedBy,
    },
    /// A tab became a favourite or a space's pin.
    TabPinned {
        to: PinTo,
    },
    /// An address was dropped on the sidebar as a pin, or a folder made.
    PinAdded {
        kind: PinKind,
    },
    /// A pin went back to the list of tabs.
    PinUnpinned,
    PinDeleted,
    /// Two tabs were made a split.
    SplitOpened {
        from: SplitFrom,
    },
    /// The omnibox opened, for a new tab or the active one's address.
    OmniboxOpened {
        new_tab: bool,
    },
    /// A suggestion of the omnibox, or a bang, was opened.
    OmniboxChose {
        kind: OmniboxPick,
        opens_in: OpensIn,
    },
    /// The sidebar was docked or taken away.
    SidebarToggled {
        docked: bool,
    },
    /// The tab switcher was opened, once however many steps it took.
    TabSwitcherUsed,
    /// The user opened the find bar.
    FindOpened,
    /// A window was opened on a profile.
    ProfileWindowOpened,
    /// The user changed a setting, to `value`, the setting's own.
    SettingChanged {
        setting: Setting,
        value: serde_json::Value,
    },
    /// A section of the Library was shown (page).
    LibraryOpened {
        section: LibrarySection,
    },
}

impl Event {
    /// The count this event adds to, and by how much. The count is named by
    /// the event, then each of its properties that is a name, in the order of
    /// their names, all joined by dots; a yes or no is named with its
    /// property, as in `sidebar_toggled.docked=true`. A number is never part
    /// of the name: it is what `tabs_archived` and `tabs_unloaded` add, and
    /// every other event adds 1.
    pub fn tally(&self) -> (String, u64) {
        let amount = match self {
            Event::TabsArchived { count } | Event::TabsUnloaded { count, .. } => *count as u64,
            _ => 1,
        };
        let Ok(Value::Object(mut fields)) = serde_json::to_value(self) else {
            unreachable!("an event is a tagged enum")
        };
        let mut name = match fields.remove("event") {
            Some(Value::String(event)) => event,
            _ => unreachable!("an event is tagged with its name"),
        };
        // Sorted here, as the map keeps them in order only by default.
        let fields: BTreeMap<String, Value> = fields.into_iter().collect();
        for (field, value) in fields {
            match value {
                Value::String(value) => name = format!("{name}.{value}"),
                Value::Bool(value) => name = format!("{name}.{field}={value}"),
                _ => {}
            }
        }
        (name, amount)
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SpaceField {
    Name,
    Icon,
    Theme,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum UnloadedBy {
    /// The user, from a tab's menu.
    Menu,
    /// Wren, as they were left unused long enough (Unload Tabs After).
    Unused,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PinTo {
    Favorites,
    Space,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PinKind {
    Address,
    Folder,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SplitFrom {
    /// A tab dropped on another, on its row or on an edge of its page.
    Tabs,
    /// A tab of the list joined to a pin.
    Pin,
}

/// What the omnibox opened.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OmniboxPick {
    Search,
    SearchHistory,
    Url,
    History,
    Bookmark,
    OpenTab,
    Calculator,
    Clipboard,
    Bang,
    /// It did something rather than open a page. Which is not said.
    Pedal,
    Other,
}

impl From<SuggestionKind> for OmniboxPick {
    fn from(kind: SuggestionKind) -> OmniboxPick {
        match kind {
            SuggestionKind::Search => OmniboxPick::Search,
            SuggestionKind::SearchHistory => OmniboxPick::SearchHistory,
            SuggestionKind::Url => OmniboxPick::Url,
            SuggestionKind::History => OmniboxPick::History,
            SuggestionKind::Bookmark => OmniboxPick::Bookmark,
            SuggestionKind::OpenTab => OmniboxPick::OpenTab,
            SuggestionKind::Calculator => OmniboxPick::Calculator,
            SuggestionKind::Clipboard => OmniboxPick::Clipboard,
            SuggestionKind::Pedal | SuggestionKind::AppPedal => OmniboxPick::Pedal,
            SuggestionKind::Other => OmniboxPick::Other,
        }
    }
}

/// Where the omnibox opened what was chosen.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OpensIn {
    CurrentTab,
    NewTab,
    BackgroundTab,
    NewWindow,
    /// The tab that has it already.
    OpenTab,
    /// Nowhere: a pedal of Wren's, which opens nothing of the omnibox's.
    Nowhere,
}

/// A setting, by its name in `Settings`.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Setting {
    ArchiveAfter,
    UnloadAfter,
    AutoPictureInPicture,
    AutomaticUpdates,
    BetaUpdates,
    LinksFromApps,
    ShareUsageData,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum LibrarySection {
    Profiles,
    Spaces,
    Boosts,
    Downloads,
}

/// The page of Wren's own that crashed.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum UiPage {
    /// A browser window's or a Mini Wren's.
    Browser,
    Settings,
    Onboarding,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum UpdateStage {
    Check,
    Download,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportEnd {
    /// It went through everything chosen, whether or not each landed.
    Finished,
    /// It stopped before bringing anything.
    Stopped,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ThingEnd {
    Landed,
    Failed,
}

/// What a Mini Wren opened on.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MiniWrenOn {
    Link,
    /// The New Tab page.
    Empty,
}

/// What caught a crash of the app, as `app_crashed` has it.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CrashKind {
    /// The app's own code panicked.
    Panic,
    /// Chromium's Crashpad: the browser, the GPU or a renderer.
    Native,
    /// The last run ended without quitting: it crashed, was forced to quit,
    /// or the machine went off.
    UncleanExit,
}

/// How a tab's page crashed.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Crash {
    Crashed,
    Killed,
    OutOfMemory,
}

impl Crash {
    /// The crash `crash` is, if it is one.
    pub fn of(crash: TabCrash) -> Option<Crash> {
        match crash {
            TabCrash::None => None,
            TabCrash::Crashed => Some(Crash::Crashed),
            TabCrash::Killed => Some(Crash::Killed),
            TabCrash::OutOfMemory => Some(Crash::OutOfMemory),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn names_the_event_beside_its_properties() {
        let event = Event::TabCrashed {
            reason: Crash::OutOfMemory,
        };
        assert_eq!(
            serde_json::to_value(event).unwrap(),
            json!({ "event": "tab_crashed", "reason": "out_of_memory" })
        );
        assert_eq!(
            serde_json::to_value(Event::DatabaseRestored).unwrap(),
            json!({ "event": "database_restored" })
        );
    }

    #[test]
    fn tallies_by_the_event_and_its_names() {
        let tally = |event: Event| event.tally();
        assert_eq!(tally(Event::PeekOpened), ("peek_opened".into(), 1));
        assert_eq!(
            tally(Event::ImportThing {
                thing: Thing::History,
                end: ThingEnd::Landed,
            }),
            ("import_thing.landed.history".into(), 1)
        );
        assert_eq!(
            tally(Event::ImportFinished {
                source: "chrome",
                end: ImportEnd::Stopped,
            }),
            ("import_finished.stopped.chrome".into(), 1)
        );
        assert_eq!(
            tally(Event::OmniboxChose {
                kind: OmniboxPick::Bang,
                opens_in: OpensIn::NewTab,
            }),
            ("omnibox_chose.bang.new_tab".into(), 1)
        );
        assert_eq!(
            tally(Event::SidebarToggled { docked: false }),
            ("sidebar_toggled.docked=false".into(), 1)
        );
        assert_eq!(
            tally(Event::SettingChanged {
                setting: Setting::ArchiveAfter,
                value: json!("12h"),
            }),
            ("setting_changed.archive_after.12h".into(), 1)
        );
        assert_eq!(
            tally(Event::TabsArchived { count: 4 }),
            ("tabs_archived".into(), 4)
        );
        assert_eq!(
            tally(Event::TabsUnloaded {
                count: 3,
                by: UnloadedBy::Unused,
            }),
            ("tabs_unloaded.unused".into(), 3)
        );
    }
}
