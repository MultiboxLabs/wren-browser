// The favicons a Gecko profile kept for its pages: its `favicons.sqlite`,
// where `moz_icons_to_pages` names each page's icons in `moz_icons`, one row
// for each size, of which some are SVGs and icons that a pin cannot keep.

use std::path::Path;

use crate::features::import::data::Favicons;
use crate::features::import::favicons;
use crate::features::import::snapshot::Snapshot;
use crate::features::import::source::ReadError;

pub fn read(profile: &Path, pages: &[String]) -> Result<Favicons, ReadError> {
    let snapshot = Snapshot::of(&profile.join("favicons.sqlite"))?;
    favicons::read(
        &snapshot.db,
        pages,
        // Only the pages it kept an image for, so that one without falls
        // back to its site's.
        "SELECT DISTINCT page_url, moz_pages_w_icons.id FROM moz_pages_w_icons
         JOIN moz_icons_to_pages ON page_id = moz_pages_w_icons.id
         JOIN moz_icons ON moz_icons.id = icon_id
         WHERE data IS NOT NULL",
        "SELECT data, width FROM moz_icons
         JOIN moz_icons_to_pages ON moz_icons_to_pages.icon_id = moz_icons.id
         WHERE page_id = ?1 AND data IS NOT NULL",
    )
}
