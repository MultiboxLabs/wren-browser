// Windows' side of platform/paths.rs: %LOCALAPPDATA%, %APPDATA%, the user's
// profile folder, and the bundled app folder beside Wren.exe.

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;

use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{
    FOLDERID_LocalAppData, FOLDERID_Profile, FOLDERID_RoamingAppData, KF_FLAG_DEFAULT,
    SHGetKnownFolderPath,
};
use windows::core::GUID;

pub fn data_dir() -> PathBuf {
    known_folder(&FOLDERID_LocalAppData)
        .or_else(|| std::env::var_os("LOCALAPPDATA").map(PathBuf::from))
        .expect("the user has a Local AppData folder")
}

pub fn roaming_data_dir() -> PathBuf {
    known_folder(&FOLDERID_RoamingAppData)
        .or_else(|| std::env::var_os("APPDATA").map(PathBuf::from))
        .expect("the user has a Roaming AppData folder")
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn home_dir() -> PathBuf {
    known_folder(&FOLDERID_Profile)
        .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from))
        .expect("the user has a profile folder")
}

pub fn resources_dir() -> PathBuf {
    let executable = std::env::current_exe().expect("the app's executable has a path");
    // `wren bundle` places resources beside Wren.exe.
    executable
        .parent()
        .expect("the executable is in the app's folder")
        .to_path_buf()
}

fn known_folder(id: &GUID) -> Option<PathBuf> {
    let raw = unsafe { SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None) }.ok()?;
    let slice = unsafe { raw.as_wide() };
    let path = PathBuf::from(OsString::from_wide(slice));
    unsafe { CoTaskMemFree(Some(raw.0.cast())) };
    (!path.as_os_str().is_empty()).then_some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_windows_standard_folders() {
        assert!(data_dir().is_absolute());
        assert!(roaming_data_dir().is_absolute());
        assert!(home_dir().is_absolute());
        assert!(resources_dir().is_absolute());
    }
}
