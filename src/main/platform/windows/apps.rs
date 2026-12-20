// Windows' side of platform/apps.rs: GetForegroundWindow finds the window in
// front before Mini Wren opens, and SetForegroundWindow brings it back when
// Mini Wren closes.

use std::path::Path;

use windows::Win32::Foundation::{CloseHandle, HWND};
use windows::Win32::System::Threading::{
    GetCurrentProcessId, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetForegroundWindow, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId, IsIconic,
    IsWindow, SW_RESTORE, SetForegroundWindow, ShowWindow,
};
use windows::core::PWSTR;

#[derive(Clone, Debug)]
pub struct RunningApp {
    hwnd: HWND,
    name: String,
}

impl RunningApp {
    pub fn activate(&self) -> bool {
        if self.hwnd.is_invalid() || !unsafe { IsWindow(Some(self.hwnd)) }.as_bool() {
            return false;
        }
        unsafe {
            if IsIconic(self.hwnd).as_bool() {
                let _ = ShowWindow(self.hwnd, SW_RESTORE);
            }
            SetForegroundWindow(self.hwnd).as_bool()
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    // Wren Runtime reports OpenURLsSource::Unknown on Windows, so no sender
    // app is known for links opened from other apps.
    pub fn from_sender(_id: String, _name: String) -> Option<RunningApp> {
        None
    }
}

pub fn frontmost_other_app() -> Option<RunningApp> {
    let hwnd = unsafe { GetForegroundWindow() };
    if hwnd.is_invalid() {
        return None;
    }
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    if pid == 0 || pid == unsafe { GetCurrentProcessId() } {
        return None;
    }
    let name = process_name(pid)
        .or_else(|| window_title(hwnd))
        .unwrap_or_default();
    Some(RunningApp { hwnd, name })
}

fn process_name(pid: u32) -> Option<String> {
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
    let mut buf = vec![0u16; 1024];
    let mut len = buf.len() as u32;
    let ok = unsafe {
        QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
    }
    .is_ok();
    let _ = unsafe { CloseHandle(handle) };
    if !ok || len == 0 {
        return None;
    }
    let path = String::from_utf16_lossy(&buf[..len as usize]);
    Path::new(&path)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty())
        .map(str::to_owned)
}

fn window_title(hwnd: HWND) -> Option<String> {
    let len = unsafe { GetWindowTextLengthW(hwnd) };
    if len <= 0 {
        return None;
    }
    let mut buf = vec![0u16; (len as usize) + 1];
    let copied = unsafe { GetWindowTextW(hwnd, &mut buf) };
    (copied > 0).then(|| String::from_utf16_lossy(&buf[..copied as usize]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_no_sending_app() {
        assert!(RunningApp::from_sender("com.example.App".into(), "Example".into()).is_none());
    }

    #[test]
    fn reads_current_process_name() {
        let name = process_name(unsafe { GetCurrentProcessId() });
        assert!(name.is_some_and(|name| !name.is_empty()));
    }
}
