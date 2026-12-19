// macOS's side of platform/installed_apps.rs: NSWorkspace finds an installed
// app, and its icon, by its bundle identifier. An app's defaults are a
// property list named for it in the user's Preferences folder.

use objc2_app_kit::NSWorkspace;
use objc2_foundation::NSString;

use super::files::image_png;
use super::paths::home_dir;
use super::property_list;

pub fn is_app_installed(id: &str) -> bool {
    NSWorkspace::sharedWorkspace()
        .URLForApplicationWithBundleIdentifier(&NSString::from_str(id))
        .is_some()
}

pub fn installed_app_icon(id: &str, size: f64, scale: f64) -> Option<Vec<u8>> {
    let workspace = NSWorkspace::sharedWorkspace();
    let app = workspace.URLForApplicationWithBundleIdentifier(&NSString::from_str(id))?;
    let path = app.path()?;
    image_png(&workspace.iconForFile(&path), size, scale)
}

pub fn macos_app_preferences(id: &str) -> Option<serde_json::Value> {
    let file = home_dir().join(format!("Library/Preferences/{id}.plist"));
    property_list::macos_read_property_list(&file).ok()
}
