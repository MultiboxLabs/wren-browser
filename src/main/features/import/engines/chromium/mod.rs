// Chromium's engine: what every Chromium-based browser keeps, in the same
// files under its data folder. A plain one is this, with its name and
// folder (sources.rs); one that keeps more wraps it (browsers/).

mod bookmarks;
mod cookies;
mod extensions;
mod favicons;
mod history;
mod profiles;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use wren::{Cookie, HistoryEntry};

use super::DataDir;
use crate::features::import::data::{Bookmarks, Favicons};
use crate::features::import::snapshot;
use crate::features::import::source::{About, Engine, ReadError, Source, SourceProfile, Survey};
use crate::platform::{self, BrowserKey};

/// The Keychain item a Chromium-based browser keeps its cookies' key in, on
/// macOS ("Chrome Safe Storage", "Chrome").
pub struct KeyItem {
    pub service: &'static str,
    pub account: &'static str,
}

pub struct Chromium {
    about: About,
    /// Its data folder, under `data_dir`.
    folder: &'static str,
    /// Optional MSIX package folder prefix under `data_dir/Packages/` and
    /// relative tail inside it (e.g. `("TheBrowserCompany.Arc_",
    /// "LocalCache/Local/Arc/User Data")`), checked before `folder`.
    msix: Option<(&'static str, &'static str)>,
    data_dir: DataDir,
    key: KeyItem,
    /// It keeps one profile, in its data folder itself.
    one_profile: bool,
}

impl Chromium {
    pub const fn new(about: About, folder: &'static str, key: KeyItem) -> Chromium {
        Chromium {
            about,
            folder,
            msix: None,
            data_dir: DataDir::Local,
            key,
            one_profile: false,
        }
    }

    /// Checks `data_dir/Packages/<prefix>*/<tail>` before falling back to
    /// `folder`, matching MSIX-packaged Windows installs regardless of the
    /// package's publisher hash.
    pub const fn with_msix_folder(self, prefix: &'static str, tail: &'static str) -> Chromium {
        Chromium {
            msix: Some((prefix, tail)),
            ..self
        }
    }

    /// One that keeps a single profile in its data folder itself.
    pub const fn with_one_profile(self) -> Chromium {
        Chromium {
            one_profile: true,
            ..self
        }
    }

    /// One that keeps its data folder in the platform's roaming data folder
    /// (`platform::roaming_data_dir`), such as Opera.
    pub const fn in_roaming_data_dir(self) -> Chromium {
        Chromium {
            data_dir: DataDir::Roaming,
            ..self
        }
    }

    /// Its data folder.
    pub fn root(&self) -> PathBuf {
        let base = self.data_dir.path();
        if let Some((prefix, tail)) = self.msix
            && let Some(found) = find_msix_folder(&base, prefix, tail)
        {
            return found;
        }
        base.join(self.folder)
    }

    /// The key it locks its cookies with, which the platform asks the user
    /// for the first time it is read while Wren runs.
    pub fn key(&self) -> Result<BrowserKey, ReadError> {
        platform::chromium_key(self.key.service, self.key.account, &self.root())
            .map_err(ReadError::Unreadable)?
            .ok_or(ReadError::Refused)
    }
}

/// Microseconds from 1601, where Chromium's time starts, to 1970.
const FROM_1601: i64 = 11_644_473_600_000_000;

/// Chromium's time, microseconds since 1601, in milliseconds since 1970;
/// 0 for none.
fn unix_ms(time: i64) -> i64 {
    if time <= 0 {
        0
    } else {
        (time - FROM_1601) / 1000
    }
}

/// `time` in Chromium's time.
fn chromium_time(time: SystemTime) -> i64 {
    super::unix_micros(time) + FROM_1601
}

impl Engine for Chromium {
    fn profiles(&self) -> Result<Vec<SourceProfile>, ReadError> {
        profiles::read(&self.root(), self.one_profile, self.about.name)
    }

    fn survey(&self, profile: &SourceProfile) -> Survey {
        let mut survey = Survey::default();
        survey.bookmarks = survey.count(bookmarks::read(&profile.folder).map(|tree| tree.count()));
        let history =
            snapshot::glance(&profile.folder.join("History")).and_then(|db| history::count(&db));
        survey.history = survey.count(history);
        let cookies =
            snapshot::glance(&cookies::path(&profile.folder)).and_then(|db| cookies::count(&db));
        survey.count_cookies(cookies);
        survey.extensions = extensions::read(&profile.folder).unwrap_or_default();
        survey
    }

    fn bookmarks(&self, profile: &SourceProfile) -> Result<Bookmarks, ReadError> {
        bookmarks::read(&profile.folder)
    }

    fn history(
        &self,
        profile: &SourceProfile,
        batch: &mut dyn FnMut(Vec<HistoryEntry>),
    ) -> Result<(), ReadError> {
        history::read(&profile.folder, batch)
    }

    fn cookies(
        &self,
        profile: &SourceProfile,
        batch: &mut dyn FnMut(Vec<Cookie>),
    ) -> Result<usize, ReadError> {
        cookies::read(self, &profile.folder, batch)
    }

    fn favicons(&self, profile: &SourceProfile, pages: &[String]) -> Result<Favicons, ReadError> {
        favicons::read(&profile.folder, pages)
    }
}

impl Source for Chromium {
    fn about(&self) -> &About {
        &self.about
    }

    fn engine(&self) -> &dyn Engine {
        self
    }
}

fn find_msix_folder(base: &Path, prefix: &str, tail: &str) -> Option<PathBuf> {
    let prefix = prefix.to_ascii_lowercase();
    let mut matches: Vec<(String, PathBuf)> = fs::read_dir(base.join("Packages"))
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_str()?.to_owned();
            if !name.to_ascii_lowercase().starts_with(&prefix) {
                return None;
            }
            let candidate = entry.path().join(tail);
            candidate.is_dir().then_some((name, candidate))
        })
        .collect();
    matches.sort_by(|a, b| a.0.cmp(&b.0));
    matches.pop().map(|(_, path)| path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_msix_folder_by_package_prefix() {
        let mut nonce = [0u8; 8];
        getrandom::fill(&mut nonce).unwrap();
        let hex: String = nonce.iter().map(|b| format!("{b:02x}")).collect();
        let base = std::env::temp_dir().join(format!("wren-msix-root-{hex}"));
        let data = base.join("Packages/Vendor.App_hash1234/LocalCache/Local/App/User Data");
        fs::create_dir_all(&data).unwrap();

        assert_eq!(
            find_msix_folder(&base, "Vendor.App_", "LocalCache/Local/App/User Data"),
            Some(data)
        );
        assert_eq!(
            find_msix_folder(&base, "Other.App_", "LocalCache/Local/App/User Data"),
            None
        );
        let _ = fs::remove_dir_all(&base);
    }
}
