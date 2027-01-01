// The Library, which the page draws in the sidebar's place
// (features/library/): the app asks for it to open. What its lists hold comes
// from the files of their own kind (downloads.rs, profiles.rs, spaces.rs).

use serde::Serialize;
use ts_rs::TS;

use super::contract::{contract, send};
use crate::features::windows::BrowserWindow;

contract! {
    /// Opens the Library at a section, or at the one it last showed if none is
    /// named.
    event Reveal = "library.reveal" (Option<LibraryReveal>);
}

/// A section of the Library to open it at.
#[derive(Serialize, TS)]
#[serde(tag = "section", rename_all = "camelCase")]
pub enum LibraryReveal {
    /// The spaces, as Manage Spaces asks for.
    Spaces,
    /// The downloads, at the one with this ID if one is named.
    Downloads { download: Option<String> },
}

/// Opens `window`'s Library, at a section if `reveal` names one.
pub fn send_library_reveal(window: &BrowserWindow, reveal: Option<LibraryReveal>) {
    send::<Reveal>(&window.page.web_view, &reveal);
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_reveal_names_its_section() {
        assert_eq!(
            serde_json::to_value(LibraryReveal::Spaces).unwrap(),
            json!({ "section": "spaces" })
        );
        let downloads = LibraryReveal::Downloads {
            download: Some("dl-1".into()),
        };
        assert_eq!(
            serde_json::to_value(downloads).unwrap(),
            json!({ "section": "downloads", "download": "dl-1" })
        );
    }
}
