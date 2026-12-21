// The update feed, as the site serves it: Velopack's `releases.<channel>.json`,
// whose assets name their GitHub release URL in `FileName`. Velopack 1.2.161
// also names the downloaded package by `FileName`, which a URL can't be, so
// this source hands Velopack each asset by the last part of its name and
// downloads it from the URL the feed gave. A feed of bare names, as `vpk`
// writes for a local test, is downloaded from beside the feed, as Velopack's
// own `HttpSource` does. Velopack's next release names local packages by the
// last part itself (`local_package_path`), and this file can go.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;
use std::sync::mpsc::Sender;

use velopack::bundle::Manifest;
use velopack::sources::{HttpSource, UpdateSource};
use velopack::{Error, VelopackAsset, VelopackAssetFeed};

pub struct Feed {
    http: HttpSource,
    /// Each asset's URL, or its name beside the feed, by the name Velopack
    /// was given.
    urls: Mutex<HashMap<String, String>>,
}

impl Feed {
    /// `url`: the folder that holds the feed.
    pub fn new(url: &str) -> Feed {
        Feed {
            http: HttpSource::new(url),
            urls: Mutex::default(),
        }
    }
}

impl UpdateSource for Feed {
    fn get_release_feed(
        &self,
        channel: &str,
        app: &Manifest,
        staged_user_id: &str,
    ) -> Result<VelopackAssetFeed, Error> {
        let mut feed = self.http.get_release_feed(channel, app, staged_user_id)?;
        let mut urls = self
            .urls
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        for asset in &mut feed.Assets {
            let name = file_name(&asset.FileName).to_owned();
            let url = std::mem::replace(&mut asset.FileName, name.clone());
            urls.insert(name, url);
        }
        Ok(feed)
    }

    fn download_release_entry(
        &self,
        asset: &VelopackAsset,
        local_file: &Path,
        progress_sender: Option<Sender<i16>>,
    ) -> Result<(), Error> {
        let url = self
            .urls
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .get(&asset.FileName)
            .cloned()
            .unwrap_or_else(|| asset.FileName.clone());
        let asset = VelopackAsset {
            FileName: url,
            ..asset.clone()
        };
        self.http
            .download_release_entry(&asset, local_file, progress_sender)
    }
}

/// The part of an asset's name or URL a local file can take: the last part
/// of its path, without a query.
fn file_name(name: &str) -> &str {
    let path = name.split(['?', '#']).next().unwrap_or(name);
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_release_url_is_named_by_its_last_part() {
        assert_eq!(
            file_name(
                "https://github.com/owner/repo/releases/download/v1.2.0/dev.multibox.wren-1.2.0-full.nupkg"
            ),
            "dev.multibox.wren-1.2.0-full.nupkg"
        );
        assert_eq!(
            file_name("https://example.com/a/Wren-1.2.0-delta.nupkg?download=1#top"),
            "Wren-1.2.0-delta.nupkg"
        );
    }

    #[test]
    fn a_bare_name_stays_as_it_is_and_a_path_is_cut_to_its_file() {
        assert_eq!(
            file_name("dev.multibox.wren-1.2.0-full.nupkg"),
            "dev.multibox.wren-1.2.0-full.nupkg"
        );
        assert_eq!(file_name("..\\..\\evil.nupkg"), "evil.nupkg");
    }
}
