// Windows' side of platform/system.rs.

use std::ffi::c_void;

use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
use windows::Win32::System::SystemInformation::{
    IMAGE_FILE_MACHINE, IMAGE_FILE_MACHINE_AMD64, IMAGE_FILE_MACHINE_ARM64, OSVERSIONINFOW,
};
use windows::Win32::System::Threading::{GetCurrentProcess, IsWow64Process2};
use windows::core::{PCWSTR, s, w};

pub const OS_NAME: &str = "windows";

// Windows' default blue, should the accent colour not be readable from DWM.
const BLUE: &str = "#0078d4";

/// The true Windows major, minor, and build numbers via `RtlGetVersion`
/// (unaffected by version-manifest lies).
pub fn os_version_numbers() -> Option<(u32, u32, u32)> {
    type RtlGetVersion = unsafe extern "system" fn(*mut OSVERSIONINFOW) -> i32;
    let ntdll = unsafe { GetModuleHandleW(w!("ntdll.dll")) }.ok()?;
    let proc = unsafe { GetProcAddress(ntdll, s!("RtlGetVersion")) }?;
    let rtl_get_version: RtlGetVersion = unsafe { std::mem::transmute(proc) };
    let mut info = OSVERSIONINFOW {
        dwOSVersionInfoSize: size_of::<OSVERSIONINFOW>() as u32,
        ..Default::default()
    };
    let status = unsafe { rtl_get_version(&mut info) };
    (status == 0).then_some((info.dwMajorVersion, info.dwMinorVersion, info.dwBuildNumber))
}

pub fn os_version() -> String {
    match os_version_numbers() {
        Some((major, minor, build)) => format!("{major}.{minor}.{build}"),
        None => "10.0.0".into(),
    }
}

pub fn machine_arch() -> Option<&'static str> {
    let mut process = IMAGE_FILE_MACHINE::default();
    let mut native = IMAGE_FILE_MACHINE::default();
    unsafe { IsWow64Process2(GetCurrentProcess(), &mut process, Some(&mut native)) }.ok()?;
    match native {
        IMAGE_FILE_MACHINE_ARM64 => Some("aarch64"),
        IMAGE_FILE_MACHINE_AMD64 => Some("x86_64"),
        _ => None,
    }
}

/// The number `name` of `key`, among the user's own registry keys, if it is there.
pub fn registry_number(key: PCWSTR, name: PCWSTR) -> Option<u32> {
    let mut value = 0u32;
    let mut size = size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key,
            name,
            RRF_RT_REG_DWORD,
            None,
            Some((&mut value as *mut u32).cast::<c_void>()),
            Some(&mut size),
        )
    };
    status.is_ok().then_some(value)
}

pub fn accent_colour() -> String {
    let dwm = w!("Software\\Microsoft\\Windows\\DWM");
    let Some(value) = registry_number(dwm, w!("AccentColor")) else {
        return BLUE.into();
    };
    // DWM's AccentColor DWORD is ABGR (0xAABBGGRR).
    let r = (value & 0xff) as u8;
    let g = ((value >> 8) & 0xff) as u8;
    let b = ((value >> 16) & 0xff) as u8;
    format!("#{r:02x}{g:02x}{b:02x}")
}

// macOS's alone: Windows keeps no other browser's files from Wren.
pub fn macos_open_full_disk_access() {}

// Wren Runtime's Warn Before Quitting prompt is macOS-only.
pub const HAS_QUIT_WARNING: bool = false;

// Windows has no global application menu bar.
pub const HAS_MAIN_MENU: bool = false;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_windows_version_and_accent_colour() {
        let (major, _, build) = os_version_numbers().expect("RtlGetVersion succeeds");
        assert!(major >= 10);
        assert!(build > 0);

        let colour = accent_colour();
        assert_eq!(colour.len(), 7);
        assert!(colour.starts_with('#'));
        assert!(colour[1..].bytes().all(|byte| byte.is_ascii_hexdigit()));
    }
}
