// The events only a window's page knows of (analytics/event.rs), which the
// page records here. The page names one of these alone: anything else fails
// to be read, and is not sent.

use serde::Deserialize;
use ts_rs::TS;
use wren::WebView;

use super::WindowRef;
use super::contract::{contract, on};
use crate::features::analytics::{self, Event, LibrarySection};

contract! {
    /// Records an event only the page knows of. The app counts it with the
    /// rest, and sends the counts if the user shares usage data.
    call Record = "analytics.record" { event: PageEvent } -> ();
}

/// An event only a window's page knows of.
#[derive(Deserialize, TS)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum PageEvent {
    LibraryOpened { section: LibrarySection },
    DownloadsShelfOpened,
}

pub fn handle(web_view: &WebView, window: &WindowRef) {
    on(web_view, window, |page, record: Record| {
        let event = match record.event {
            PageEvent::LibraryOpened { section } => Event::LibraryOpened { section },
            PageEvent::DownloadsShelfOpened => Event::DownloadsShelfOpened,
        };
        let state = page.state()?;
        analytics::record(&state, event);
        Ok(())
    });
}
