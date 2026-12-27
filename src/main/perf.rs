// The sidebar's performance run (scripts/perf.ts). The script names a file
// of its settings in WREN_PERF; the page reads them, runs its scenarios
// against the sidebar (src/renderer/perf/), and reports here, one JSON line
// at a time, to the file the settings name. Only a Dev build takes it.
// During a run, each window counts what its page is sent (`PageCounts`), so
// the page measures the channel without doing the work itself.

use std::cell::RefCell;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;
use wren::MenuItem;

use crate::app::channel::Channel;

/// What the run's script and its page tell each other, which the app only
/// carries: src/renderer/perf/run-data.ts has its types.
#[derive(Clone, Serialize, Deserialize, TS)]
#[ts(rename = "RunData")]
pub struct RunData(#[ts(type = "unknown")] pub Value);

pub struct Perf {
    /// The script's settings, as the page reads them.
    pub config: Value,
    output: PathBuf,
}

impl Perf {
    /// The data folder of a run, in place of the channel's: a run opens
    /// hundreds of tabs, which the user's session must not restore. The
    /// script clears it before each run (as `dataFolder` there).
    const DATA_FOLDER: &str = "Wren Perf";

    /// This run's data folder: `DATA_FOLDER`, or one of its own by its number
    /// (`slot` in its settings) for a run beside others, as Chromium opens a
    /// data folder once.
    pub fn data_folder(&self) -> String {
        match self.config.get("slot").and_then(Value::as_u64) {
            Some(slot) => format!("{} {slot}", Self::DATA_FOLDER),
            None => Self::DATA_FOLDER.into(),
        }
    }

    /// The run WREN_PERF asks for, if it does and this is a Dev build.
    pub fn from_env(channel: Channel) -> Option<Perf> {
        if !matches!(channel, Channel::Dev) {
            return None;
        }
        let path = std::env::var_os("WREN_PERF")?;
        let config: Value = match fs::read(&path).map(|bytes| serde_json::from_slice(&bytes)) {
            Ok(Ok(config)) => config,
            _ => {
                eprintln!("Wren could not read the performance run's settings.");
                return None;
            }
        };
        let output = PathBuf::from(config.get("output")?.as_str()?);
        Some(Perf { config, output })
    }

    /// Chromium switches for a run: Chromium stops drawing a page whose
    /// window is covered, and slows its timers, and a run's page must go on
    /// as if it were seen, behind the user's windows or once one of them
    /// covers it. A run that waits for a frame would otherwise wait until
    /// its window is uncovered.
    pub fn chromium_switches(&self) -> Vec<String> {
        let mut switches = vec![
            "--disable-backgrounding-occluded-windows".into(),
            "--disable-renderer-backgrounding".into(),
            "--disable-background-timer-throttling".into(),
        ];
        // A run that records a trace (scripts/run/trace.ts), or waits for its
        // tabs' pages to be still (scripts/shots/devtools.ts), does it over
        // DevTools' port.
        if let Some(port) = self.config.get("devtoolsPort").and_then(Value::as_u64) {
            switches.push(format!("--remote-debugging-port={port}"));
        }
        switches
    }

    /// Whether the script started the run behind the user's windows
    /// (`background` in its settings), where the app is to stay: showing a
    /// window would otherwise bring the app in front of what the user is
    /// doing.
    pub fn stays_behind(&self) -> bool {
        self.config.get("background").and_then(Value::as_bool) == Some(true)
    }

    /// Whether the run's profiles get the ad blocker (`blockAds` in its
    /// settings), as the website's screenshots do, which show real sites. A
    /// run that measures or checks the app alone leaves it out.
    pub fn blocks_ads(&self) -> bool {
        self.config.get("blockAds").and_then(Value::as_bool) == Some(true)
    }

    /// Adds one of the page's reports to the output, on a line of its own.
    pub fn record(&self, entry: &Value) -> io::Result<()> {
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.output)?;
        writeln!(file, "{entry}")
    }
}

/// What a window's page has been sent of its tabs during a run, which the
/// page reads and clears (`perf.counts`).
#[derive(Default)]
pub struct PageCounts(RefCell<Counts>);

/// What a page has been sent of its tabs since it last asked.
#[derive(Default, Serialize, TS)]
#[ts(rename = "PerfCounts")]
pub struct Counts {
    /// The length of each message of tabs, in bytes of JSON.
    bytes: Vec<usize>,
    /// How many batches of Chromium's changes sent the page any.
    batches: u32,
}

impl PageCounts {
    /// A message of tabs went to the page, of `bytes`.
    pub fn sent(&self, bytes: usize) {
        self.0.borrow_mut().bytes.push(bytes);
    }

    /// How many messages of tabs have gone since the last `take`.
    pub fn messages(&self) -> usize {
        self.0.borrow().bytes.len()
    }

    /// A batch of changes is done: it counts if the page has been sent
    /// more than `before` messages since it started.
    pub fn batch_done(&self, before: usize) {
        let mut counts = self.0.borrow_mut();
        if counts.bytes.len() > before {
            counts.batches += 1;
        }
    }

    /// The counts so far, starting again from none.
    pub fn take(&self) -> Counts {
        self.0.take()
    }
}

/// A menu's items as one line of text, which a run reads in place of the menu:
/// their labels, with " | " for each line between them, a disabled one in
/// brackets, and a submenu's label followed by ">".
pub fn menu_text(items: &[MenuItem]) -> String {
    let mut sections = vec![Vec::new()];
    for item in items {
        let label = match item {
            MenuItem::Separator => {
                sections.push(Vec::new());
                continue;
            }
            MenuItem::Item {
                label,
                enabled: true,
                ..
            } => label.clone(),
            MenuItem::Item { label, .. } => format!("[{label}]"),
            MenuItem::Submenu { label, .. } => format!("{} >", label.as_deref().unwrap_or("")),
            _ => continue,
        };
        if let Some(section) = sections.last_mut() {
            section.push(label);
        }
    }
    let sections: Vec<String> = sections.iter().map(|section| section.join(", ")).collect();
    sections.join(" | ")
}

/// The ID of the enabled item labelled `wanted`, in a menu or a submenu of it.
pub fn item_labelled(items: &[MenuItem], wanted: &str) -> Option<String> {
    items.iter().find_map(|item| match item {
        MenuItem::Item {
            id,
            label,
            enabled: true,
            ..
        } if label == wanted => Some(id.clone()),
        MenuItem::Submenu { items, .. } => item_labelled(items, wanted),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn run(config: Value) -> Perf {
        Perf {
            config,
            output: PathBuf::new(),
        }
    }

    #[test]
    fn a_run_stays_behind_only_when_its_settings_say_so() {
        assert!(run(json!({ "background": true })).stays_behind());
        assert!(!run(json!({ "background": false })).stays_behind());
        assert!(!run(json!({})).stays_behind());
    }

    #[test]
    fn a_numbered_run_has_a_data_folder_of_its_own() {
        assert_eq!(run(json!({})).data_folder(), "Wren Perf");
        assert_eq!(run(json!({ "slot": 2 })).data_folder(), "Wren Perf 2");
    }

    #[test]
    fn a_run_blocks_ads_only_when_its_settings_say_so() {
        assert!(run(json!({ "blockAds": true })).blocks_ads());
        assert!(!run(json!({})).blocks_ads());
    }
}
