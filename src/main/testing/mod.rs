// Page-driven runs started by `bun run test:perf`, `bun run test:e2e` and
// `bun run shots` (scripts/run/page-run.ts). The script sets `WREN_PERF` to a
// JSON config file; the page reads it, drives the app through `ipc/perf.rs`
// and appends JSON lines to the configured output file. Ships in the binary
// but activates only in Dev builds.

mod counts;
mod menu;

pub use counts::{Counts, PageCounts};
pub use menu::{item_labelled, menu_text};

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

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
    /// Isolated data folder so automated runs never touch the user's session.
    const DATA_FOLDER: &str = "Wren Perf";

    /// This run's data folder, suffixed with `slot` when running in parallel.
    pub fn data_folder(&self) -> String {
        match self.config.get("slot").and_then(Value::as_u64) {
            Some(slot) => format!("{} {slot}", Self::DATA_FOLDER),
            None => Self::DATA_FOLDER.into(),
        }
    }

    /// Loads the run from `WREN_PERF` if present and this is a Dev build.
    pub fn from_env(channel: Channel) -> Option<Perf> {
        if !matches!(channel, Channel::Dev) {
            return None;
        }
        let path = std::env::var_os("WREN_PERF")?;
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) => {
                eprintln!(
                    "Wren could not read WREN_PERF settings at {}: {error}",
                    Path::new(&path).display()
                );
                return None;
            }
        };
        match Self::parse(&bytes) {
            Ok(perf) => Some(perf),
            Err(error) => {
                eprintln!("{error}");
                None
            }
        }
    }

    fn parse(bytes: &[u8]) -> Result<Perf, String> {
        let config: Value = serde_json::from_slice(bytes)
            .map_err(|error| format!("Wren could not parse WREN_PERF settings: {error}"))?;
        let output = config
            .get("output")
            .and_then(Value::as_str)
            .filter(|path| !path.is_empty())
            .map(PathBuf::from)
            .ok_or_else(|| {
                "Wren ignored WREN_PERF settings: missing or non-string \"output\" path.".to_owned()
            })?;
        Ok(Perf { config, output })
    }

    /// Chromium switches that keep occluded windows drawing and timers firing
    /// during automated runs, plus `--remote-debugging-port` when requested.
    pub fn chromium_switches(&self) -> Vec<String> {
        let mut switches = vec![
            "--disable-backgrounding-occluded-windows".into(),
            "--disable-renderer-backgrounding".into(),
            "--disable-background-timer-throttling".into(),
        ];
        if let Some(port) = self.config.get("devtoolsPort").and_then(Value::as_u64) {
            switches.push(format!("--remote-debugging-port={port}"));
        }
        switches
    }

    /// Whether the run stays behind the user's windows (`background: true`).
    pub fn stays_behind(&self) -> bool {
        self.config.get("background").and_then(Value::as_bool) == Some(true)
    }

    /// Whether the run enables the shipped ad blocker (`blockAds: true`, used
    /// for website screenshots of live sites).
    pub fn blocks_ads(&self) -> bool {
        self.config.get("blockAds").and_then(Value::as_bool) == Some(true)
    }

    /// Appends one JSON report line to the run's output file.
    pub fn record(&self, entry: &Value) -> io::Result<()> {
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.output)?;
        writeln!(file, "{entry}")
    }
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

    #[test]
    fn parse_rejects_malformed_or_missing_output_with_clear_error() {
        let ok = Perf::parse(br#"{"output":"/tmp/run.jsonl","slot":1}"#).unwrap();
        assert_eq!(ok.output, PathBuf::from("/tmp/run.jsonl"));
        assert_eq!(ok.data_folder(), "Wren Perf 1");

        let invalid_json = Perf::parse(b"{not json").err().unwrap();
        assert!(invalid_json.contains("parse"));

        let missing_output = Perf::parse(br#"{"slot":1}"#).err().unwrap();
        assert!(missing_output.contains("\"output\""));

        let non_string_output = Perf::parse(br#"{"output":42}"#).err().unwrap();
        assert!(non_string_output.contains("\"output\""));

        let empty_output = Perf::parse(br#"{"output":""}"#).err().unwrap();
        assert!(empty_output.contains("\"output\""));
    }
}
