// macOS's side of platform/apps.rs: NSWorkspace finds the frontmost running
// app, and NSRunningApplication brings a running app back to the front by its
// bundle identifier.

use objc2_app_kit::{NSApplicationActivationOptions, NSRunningApplication, NSWorkspace};
use objc2_foundation::NSString;

#[derive(Clone, Debug)]
pub struct RunningApp {
    id: String,
    name: String,
}

impl RunningApp {
    pub fn activate(&self) -> bool {
        let running = NSRunningApplication::runningApplicationsWithBundleIdentifier(
            &NSString::from_str(&self.id),
        );
        running
            .firstObject()
            .is_some_and(|app| app.activateWithOptions(NSApplicationActivationOptions::empty()))
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn from_sender(id: String, name: String) -> Option<RunningApp> {
        Some(RunningApp { id, name })
    }
}

pub fn frontmost_other_app() -> Option<RunningApp> {
    let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
    let own = NSRunningApplication::currentApplication();
    if app.processIdentifier() == own.processIdentifier() {
        return None;
    }
    let id = app.bundleIdentifier()?.to_string();
    let name = app
        .localizedName()
        .map_or_else(|| id.clone(), |name| name.to_string());
    Some(RunningApp { id, name })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_sending_app_as_named() {
        let app = RunningApp::from_sender("com.example.App".into(), "Example".into()).unwrap();
        assert_eq!(app.name(), "Example");
    }
}
