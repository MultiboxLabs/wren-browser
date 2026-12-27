// Chromium's side panel, which Chromium keeps and Wren's page draws
// (ipc/side_panel.rs).

use wren::Browser;

use crate::analytics::Event;
use crate::app::State;

/// Opens `browser`'s side panel of `id`, Chromium's name for it, and counts it.
pub fn show_side_panel(state: &State, browser: &Browser, id: &str) -> Result<(), String> {
    browser
        .show_side_panel(id)
        .map_err(|error| format!("{error:?}"))?;
    state.analytics.record(Event::SidePanelOpened);
    Ok(())
}
