# Analytics that arrive and answer something

- **Status:** completed in `47ea051e` (delivery), `b9248671` (daily report), `dd3aa6fd` (setup and cuts) and `35d69d9e` (new counts). It replaces the one event a launch that [the first plan](../old/analytics.md) ended with.
- **Events:** `app_opened` at launch; `usage` at quit and for each day of use, with the counts, the active minutes and the setup; `app_crashed` for each crash of the last run. Each carries the version and platform of the run it describes.
- **Settled by the user:** more than one event a launch; `arch` is the machine's, with `build_arch` beside it; only `tab_opened`, `tab_closed`, `downloads_shelf_opened`, `side_panel_opened` and `extension_pinned` went; counts saved by older versions are dropped; the opt-out and when the first `app_opened` is sent stay as they were.
- **Found on the way:** Chromium closes the Browsers before Wren hears of a quit, so the setup is read each minute Wren is in front, and a run under a minute has none. A run without its database sends nothing, as it cannot read whether the user shares usage data.
- **Limits:** a day is UTC's. An unclean exit can be a force quit or a power cut. An event sent again after a crash keeps its UUID, and PostHog removes the repeat in time, not at once.
- **Checked:** every static check and unit test, on macOS and Windows. No second reader looked at its structure, as the user chose.
- **Not seen working:** any event arriving in PostHog, and closing tabs in the app since the close counts went. Saved PostHog insights may use dropped names, or crash locations, which are properties of `app_crashed` now.
