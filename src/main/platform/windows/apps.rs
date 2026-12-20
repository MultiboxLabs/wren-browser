// Windows' side of platform/apps.rs. None here yet: Windows names no app
// it was opened from, and finds no other app in front, until Plan 3 of
// WINDOWS_CHECKLIST.md gives it its own.

#[derive(Clone, Debug)]
pub struct RunningApp;

impl RunningApp {
    pub fn activate(&self) -> bool {
        false
    }

    pub fn name(&self) -> &str {
        ""
    }

    pub fn from_sender(_id: String, _name: String) -> Option<RunningApp> {
        None
    }
}

pub fn frontmost_other_app() -> Option<RunningApp> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_no_sending_app() {
        assert!(RunningApp::from_sender("com.example.App".into(), "Example".into()).is_none());
    }
}
