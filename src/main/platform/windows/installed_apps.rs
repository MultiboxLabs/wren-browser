// Windows' side of platform/installed_apps.rs: locates installed Win32 apps
// through App Paths, StartMenuInternet, Uninstall, and Local AppData paths,
// and MSIX packages through AppModel's package repository, extracting high-
// resolution PNG icons via files.rs's WIC helpers.

use std::ffi::c_void;
use std::fs;
use std::path::{Path, PathBuf};

use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, RRF_RT_REG_EXPAND_SZ, RRF_RT_REG_SZ,
    RegCloseKey, RegEnumKeyExW, RegGetValueW, RegOpenKeyExW,
};
use windows::core::{HSTRING, PCWSTR, PWSTR};

use super::files::{image_file_to_png, shell_file_icon};
use super::paths::data_dir;

const APP_PATHS: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths";
const START_MENU_INTERNET: &str = r"SOFTWARE\Clients\StartMenuInternet";
const UNINSTALL: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";
const UNINSTALL_WOW64: &str = r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall";
const APPX_PACKAGES: &str = r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\Repository\Packages";

enum Installed {
    Executable(PathBuf),
    Package(PathBuf),
}

pub fn is_app_installed(id: &str) -> bool {
    find_app(id).is_some()
}

pub fn installed_app_icon(id: &str, size: f64, scale: f64) -> Option<Vec<u8>> {
    match find_app(id)? {
        Installed::Executable(exe) => shell_file_icon(&exe, size, scale),
        Installed::Package(root) => msix_package_icon(&root, size, scale),
    }
}

// macOS's alone: Windows apps keep no property lists.
pub fn macos_app_preferences(_id: &str) -> Option<serde_json::Value> {
    None
}

#[derive(Debug, PartialEq, Eq)]
enum Locator<'a> {
    Package(&'a str),
    Local(&'a str),
    Executable(&'a str),
}

// Parses one or more `;`-separated locators as documented in
// `platform/installed_apps.rs`.
fn parse_locators(id: &str) -> Vec<Locator<'_>> {
    id.split(';')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(|part| {
            if let Some(prefix) = part.strip_prefix("package:") {
                Locator::Package(prefix)
            } else if let Some(rel) = part.strip_prefix("local:") {
                Locator::Local(rel)
            } else {
                Locator::Executable(part)
            }
        })
        .collect()
}

fn find_app(id: &str) -> Option<Installed> {
    for locator in parse_locators(id) {
        match locator {
            Locator::Package(prefix) => {
                if let Some(root) = find_msix_package(prefix) {
                    return Some(Installed::Package(root));
                }
            }
            Locator::Local(rel) => {
                let path = data_dir().join(rel);
                if path.is_file() {
                    return Some(Installed::Executable(path));
                }
            }
            Locator::Executable(exe) => {
                if let Some(path) = find_win32_executable(exe) {
                    return Some(Installed::Executable(path));
                }
            }
        }
    }
    None
}

fn find_win32_executable(exe: &str) -> Option<PathBuf> {
    for hive in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        let key = format!(r"{APP_PATHS}\{exe}");
        if let Some(raw) = reg_string(hive, &key, None)
            && let Some(path) = existing_path(&strip_quotes(&raw))
        {
            return Some(path);
        }
    }
    for hive in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        for subkey in reg_subkeys(hive, START_MENU_INTERNET) {
            let key = format!(r"{START_MENU_INTERNET}\{subkey}\shell\open\command");
            if let Some(raw) = reg_string(hive, &key, None)
                && let Some(path) = parse_command_exe(&raw)
                && file_name_eq(&path, exe)
                && path.is_file()
            {
                return Some(path);
            }
        }
    }
    for (hive, base) in [
        (HKEY_CURRENT_USER, UNINSTALL),
        (HKEY_LOCAL_MACHINE, UNINSTALL),
        (HKEY_LOCAL_MACHINE, UNINSTALL_WOW64),
    ] {
        for subkey in reg_subkeys(hive, base) {
            let key = format!(r"{base}\{subkey}");
            if let Some(loc) = reg_string(hive, &key, Some("InstallLocation")) {
                let candidate = PathBuf::from(strip_quotes(&loc)).join(exe);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
            if let Some(icon) = reg_string(hive, &key, Some("DisplayIcon"))
                && let Some(path) = parse_display_icon_path(&icon)
                && file_name_eq(&path, exe)
                && path.is_file()
            {
                return Some(path);
            }
        }
    }
    None
}

fn find_msix_package(prefix: &str) -> Option<PathBuf> {
    let prefix = prefix.to_ascii_lowercase();
    let mut matches: Vec<(String, PathBuf)> = reg_subkeys(HKEY_CURRENT_USER, APPX_PACKAGES)
        .into_iter()
        .filter(|name| name.to_ascii_lowercase().starts_with(&prefix))
        .filter_map(|name| {
            let key = format!(r"{APPX_PACKAGES}\{name}");
            let folder = PathBuf::from(reg_string(
                HKEY_CURRENT_USER,
                &key,
                Some("PackageRootFolder"),
            )?);
            folder.is_dir().then_some((name, folder))
        })
        .collect();
    // Prefer the highest version if multiple package revisions remain registered.
    matches.sort_by(|(a, _), (b, _)| {
        package_version(a)
            .cmp(&package_version(b))
            .then_with(|| a.cmp(b))
    });
    matches.pop().map(|(_, folder)| folder)
}

// Parses the numeric version segment of an MSIX PackageFullName
// (`<Name>_<Major>.<Minor>.<Build>.<Revision>_<Arch>_...`) so `1.10.0` sorts
// above `1.9.0`.
fn package_version(full_name: &str) -> Vec<u64> {
    full_name
        .split('_')
        .nth(1)
        .map(|ver| {
            ver.split('.')
                .map(|part| part.parse::<u64>().unwrap_or(0))
                .collect()
        })
        .unwrap_or_default()
}

fn msix_package_icon(root: &Path, size: f64, scale: f64) -> Option<Vec<u8>> {
    let manifest = fs::read_to_string(root.join("AppxManifest.xml")).ok()?;
    for attr in ["Square150x150Logo", "Square44x44Logo"] {
        if let Some(rel) = xml_attr(&manifest, attr)
            && let Some(asset) = resolve_msix_asset(root, &rel)
            && let Some(png) = image_file_to_png(&asset, size, scale)
        {
            return Some(png);
        }
    }
    if let Some(rel) = xml_element_text(&manifest, "Logo")
        && let Some(asset) = resolve_msix_asset(root, &rel)
        && let Some(png) = image_file_to_png(&asset, size, scale)
    {
        return Some(png);
    }
    if let Some(exe) = xml_attr(&manifest, "Executable") {
        let path = root.join(exe);
        if path.is_file() {
            return shell_file_icon(&path, size, scale);
        }
    }
    None
}

// Resolves an MSIX manifest asset path such as `Assets\Logo.png` to the
// highest-resolution matching scaled asset on disk (e.g. `Logo.scale-400.png`
// or `Logo.targetsize-256.png`).
fn resolve_msix_asset(root: &Path, relative: &str) -> Option<PathBuf> {
    let normalized = relative.replace('\\', "/");
    let direct = root.join(&normalized);
    let parent = direct.parent()?;
    let stem = direct.file_stem()?.to_str()?;
    let ext = direct.extension().and_then(|e| e.to_str()).unwrap_or("png");
    let stem_lower = stem.to_ascii_lowercase();
    let ext_lower = ext.to_ascii_lowercase();
    let mut best: Option<(u32, PathBuf)> = None;
    if let Ok(entries) = fs::read_dir(parent) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(file_ext) = path.extension().and_then(|e| e.to_str()) else {
                continue;
            };
            if !file_ext.eq_ignore_ascii_case(&ext_lower) {
                continue;
            }
            let Some(file_stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let lower = file_stem.to_ascii_lowercase();
            let score = if lower == stem_lower {
                100
            } else if let Some(qualifiers) = lower.strip_prefix(&format!("{stem_lower}.")) {
                if qualifiers.contains("contrast-") {
                    continue;
                }
                qualifier_score(qualifiers)
            } else {
                continue;
            };
            if best
                .as_ref()
                .is_none_or(|(best_score, _)| score > *best_score)
            {
                best = Some((score, path));
            }
        }
    }
    best.map(|(_, path)| path)
        .or_else(|| direct.is_file().then_some(direct))
}

fn qualifier_score(qualifiers: &str) -> u32 {
    let mut score = 50u32;
    for part in qualifiers.split('_') {
        if let Some(scale) = part
            .strip_prefix("scale-")
            .and_then(|n| n.parse::<u32>().ok())
        {
            score = score.max(scale);
        } else if let Some(target) = part
            .strip_prefix("targetsize-")
            .and_then(|n| n.parse::<u32>().ok())
        {
            score = score.max(target);
        }
    }
    if qualifiers.contains("unplated") {
        score += 1;
    }
    score
}

fn xml_attr(xml: &str, name: &str) -> Option<String> {
    let needle = format!("{name}=\"");
    let start = xml.find(&needle)? + needle.len();
    let end = xml[start..].find('"')?;
    let value = xml[start..start + end].trim();
    (!value.is_empty()).then(|| value.to_owned())
}

fn xml_element_text(xml: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = xml.find(&open)? + open.len();
    let end = xml[start..].find(&close)?;
    let value = xml[start..start + end].trim();
    (!value.is_empty()).then(|| value.to_owned())
}

fn strip_quotes(text: &str) -> String {
    text.trim().trim_matches('"').trim().to_owned()
}

fn parse_command_exe(command: &str) -> Option<PathBuf> {
    let trimmed = command.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(rest) = trimmed.strip_prefix('"') {
        let end = rest.find('"')?;
        let exe = rest[..end].trim();
        return (!exe.is_empty()).then(|| PathBuf::from(exe));
    }
    // Unquoted command line: look for `.exe` boundary to preserve spaces in paths.
    let lower = trimmed.to_ascii_lowercase();
    if let Some(pos) = lower.find(".exe") {
        return Some(PathBuf::from(&trimmed[..pos + 4]));
    }
    trimmed.split_whitespace().next().map(PathBuf::from)
}

fn parse_display_icon_path(icon: &str) -> Option<PathBuf> {
    let trimmed = icon.trim();
    if trimmed.is_empty() {
        return None;
    }
    let without_index = match trimmed.rfind(',') {
        Some(comma) if trimmed[comma + 1..].trim().parse::<i32>().is_ok() => &trimmed[..comma],
        _ => trimmed,
    };
    let clean = strip_quotes(without_index);
    (!clean.is_empty()).then(|| PathBuf::from(clean))
}

fn file_name_eq(path: &Path, expected: &str) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.eq_ignore_ascii_case(expected))
}

fn existing_path(path: &str) -> Option<PathBuf> {
    let path = PathBuf::from(path);
    path.is_file().then_some(path)
}

fn reg_string(hive: HKEY, subkey: &str, value: Option<&str>) -> Option<String> {
    let subkey = HSTRING::from(subkey);
    let value_name = value.map(HSTRING::from);
    let value_ptr = value_name
        .as_ref()
        .map_or(PCWSTR::null(), |name| PCWSTR(name.as_ptr()));
    let mut size = 0u32;
    let status = unsafe {
        RegGetValueW(
            hive,
            &subkey,
            value_ptr,
            RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ,
            None,
            None,
            Some(&mut size),
        )
    };
    if status != ERROR_SUCCESS || size < 2 {
        return None;
    }
    let mut buf = vec![0u16; (size as usize).div_ceil(2)];
    let status = unsafe {
        RegGetValueW(
            hive,
            &subkey,
            value_ptr,
            RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ,
            None,
            Some(buf.as_mut_ptr().cast::<c_void>()),
            Some(&mut size),
        )
    };
    if status != ERROR_SUCCESS {
        return None;
    }
    let len = buf.iter().position(|&unit| unit == 0).unwrap_or(buf.len());
    let text = String::from_utf16_lossy(&buf[..len]);
    (!text.is_empty()).then_some(text)
}

fn reg_subkeys(hive: HKEY, subkey: &str) -> Vec<String> {
    let mut key = HKEY::default();
    if unsafe { RegOpenKeyExW(hive, &HSTRING::from(subkey), None, KEY_READ, &mut key) }
        != ERROR_SUCCESS
    {
        return Vec::new();
    }
    let mut names = Vec::new();
    let mut index = 0u32;
    let mut buf = vec![0u16; 512];
    loop {
        let mut len = buf.len() as u32;
        let status = unsafe {
            RegEnumKeyExW(
                key,
                index,
                Some(PWSTR(buf.as_mut_ptr())),
                &mut len,
                None,
                None,
                None,
                None,
            )
        };
        if status != ERROR_SUCCESS {
            break;
        }
        names.push(String::from_utf16_lossy(&buf[..len as usize]));
        index += 1;
    }
    let _ = unsafe { RegCloseKey(key) };
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_command_lines_and_display_icons() {
        assert_eq!(
            parse_command_exe(r#""C:\Program Files\App\browser.exe" -- "%1""#),
            Some(PathBuf::from(r"C:\Program Files\App\browser.exe"))
        );
        assert_eq!(
            parse_command_exe(r"C:\Program Files\App\browser.exe %1"),
            Some(PathBuf::from(r"C:\Program Files\App\browser.exe"))
        );
        assert_eq!(
            parse_display_icon_path(r#""C:\Program Files\App\browser.exe",0"#),
            Some(PathBuf::from(r"C:\Program Files\App\browser.exe"))
        );
        assert_eq!(
            parse_display_icon_path(r"C:\Users\Me\App\browser.exe,-101"),
            Some(PathBuf::from(r"C:\Users\Me\App\browser.exe"))
        );
    }

    #[test]
    fn resolves_highest_scale_msix_asset() {
        let mut nonce = [0u8; 8];
        getrandom::fill(&mut nonce).unwrap();
        let hex: String = nonce.iter().map(|b| format!("{b:02x}")).collect();
        let root = std::env::temp_dir().join(format!("wren-msix-test-{hex}"));
        let assets = root.join("Assets");
        fs::create_dir_all(&assets).unwrap();
        fs::write(assets.join("Logo.scale-100.png"), b"100").unwrap();
        fs::write(assets.join("Logo.scale-200.png"), b"200").unwrap();
        fs::write(assets.join("Logo.scale-400_contrast-white.png"), b"hc").unwrap();

        let chosen = resolve_msix_asset(&root, r"Assets\Logo.png").unwrap();
        let _ = fs::remove_dir_all(&root);
        assert_eq!(chosen.file_name().unwrap(), "Logo.scale-200.png");
    }

    #[test]
    fn parses_locator_lists() {
        assert_eq!(
            parse_locators("package:Vendor.App_; app.exe ; local:Vendor/App/app.exe"),
            vec![
                Locator::Package("Vendor.App_"),
                Locator::Executable("app.exe"),
                Locator::Local("Vendor/App/app.exe"),
            ]
        );
    }

    #[test]
    fn compares_msix_package_versions_numerically() {
        assert!(
            package_version("Vendor.App_1.10.0.0_x64__hash")
                > package_version("Vendor.App_1.9.0.0_x64__hash")
        );
    }

    #[test]
    fn reports_missing_app_honestly() {
        assert!(!is_app_installed("wren-nonexistent-app-9999.exe"));
        assert!(installed_app_icon("wren-nonexistent-app-9999.exe", 112.0, 2.0).is_none());
    }
}
