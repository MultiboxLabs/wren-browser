// A download's menu, in the shelf and the Library. What is chosen is done
// by `downloads::choose`.

use wren::{DownloadActions, DownloadState, Error, MainThread, MenuItem, NativeView};

use crate::app::strings;
use crate::downloads;

pub const OPEN: &str = "open";
pub const SHOW: &str = "show";
pub const COPY_LINK: &str = "copy-link";
pub const OPEN_WHEN_DONE: &str = "open-when-done";
pub const REMOVE: &str = "remove";

/// Items for a download's context menu, as `state` has it.
pub fn download_menu_items(state: &DownloadState) -> Vec<MenuItem> {
    let available = state.actions;
    let mut items = Vec::new();
    if available.contains(DownloadActions::OPEN) {
        items.push(MenuItem::item(OPEN, strings::menus::download::OPEN));
    }
    if available.contains(DownloadActions::SHOW_IN_FINDER) {
        #[cfg(target_os = "macos")]
        let show_label = strings::menus::download::SHOW_IN_FINDER;
        #[cfg(not(target_os = "macos"))]
        let show_label = strings::menus::download::SHOW_IN_EXPLORER;
        items.push(MenuItem::item(SHOW, show_label));
    }
    items.push(MenuItem::item(
        COPY_LINK,
        strings::menus::download::COPY_DOWNLOAD_LINK,
    ));
    if available.contains(DownloadActions::OPEN_WHEN_DONE) {
        items.extend([
            MenuItem::Separator,
            MenuItem::Item {
                id: OPEN_WHEN_DONE.into(),
                label: strings::menus::download::ALWAYS_OPEN_FILES_OF_THIS_TYPE.into(),
                enabled: true,
                checked: state.open_when_done,
            },
        ]);
    }
    if downloads::removable(state) {
        items.extend([
            MenuItem::Separator,
            MenuItem::item(REMOVE, strings::menus::download::REMOVE_FROM_LIST),
        ]);
    }
    items
}

/// Shows the menu of a download, as `state` has it, at `point` in the
/// page's `view`, and hands what is chosen to `done`.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn show_download_menu(
    mt: MainThread,
    view: NativeView,
    state: &DownloadState,
    point: (f64, f64),
    done: impl FnOnce(Option<String>) + 'static,
) -> Result<(), Error> {
    let items = download_menu_items(state);
    super::show_context_menu(mt, view, point, &items, done)
}
