// Running apps beside Wren, as the platform knows them: who was in front
// before Mini Wren opened, and bringing them back as it closes.

use super::current;

/// An app that is running, as the platform knows it.
#[derive(Clone, Debug)]
pub struct RunningApp(current::apps::RunningApp);

impl RunningApp {
    /// Brings this app to the front, if it is still running, as switching
    /// to it does. Whether it was running.
    pub fn activate(&self) -> bool {
        self.0.activate()
    }

    /// Its name, for diagnostics (on macOS, its localised name; on Windows,
    /// its executable name or window title).
    pub fn name(&self) -> &str {
        self.0.name()
    }

    /// The running app that sent a URL to open (`OpenURLsRequest`), from its
    /// platform ID (on macOS, its bundle identifier) and display name.
    pub fn from_sender(id: String, name: String) -> Option<RunningApp> {
        current::apps::RunningApp::from_sender(id, name).map(RunningApp)
    }
}

/// The app in front, if it is not Wren.
pub fn frontmost_other_app() -> Option<RunningApp> {
    current::apps::frontmost_other_app().map(RunningApp)
}
