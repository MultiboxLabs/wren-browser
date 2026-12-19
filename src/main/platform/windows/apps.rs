// Windows' side of platform/apps.rs (stubbed until Plan 3).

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
