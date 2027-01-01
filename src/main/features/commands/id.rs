// Typed identifiers for Wren's own main-menu and shortcut commands.
//
// Command IDs are stored in the user's shortcuts database (db/shortcuts.rs)
// and mirrored in the renderer (src/renderer/pages/settings/panes/shortcuts/commands.ts), so
// existing string values must never be renamed.

use crate::db::SpaceId;

/// Prefix for a space-switching command (`space:<id>`).
const SPACE_PREFIX: &str = "space:";
/// Prefix for a favourite-opening command (`favorite:<1..=9>`).
pub const FAVORITE_PREFIX: &str = "favorite:";

/// Every fixed main-menu or app-shortcut command ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FixedCommand {
    NewWindow,
    NewIncognitoWindow,
    NewMiniWren,
    NewTab,
    OpenCommandBar,
    OpenAsTab,
    CloseTab,
    CloseWindow,
    CopyUrl,
    DuplicateTab,
    MoveTabUp,
    MoveTabDown,
    MoveTabLeft,
    MoveTabRight,
    MoveTabToRowAbove,
    MoveTabToRowBelow,
    SelectNextTab,
    SelectPreviousTab,
    WidenPage,
    NarrowPage,
    Back,
    ToggleSidebar,
    ToggleAddressBar,
    ToggleFullScreen,
    Quit,
    ShowLibrary,
    ShowDownloads,
    ShowSpaces,
    ManageExtensions,
    ShowSettings,
    SetDefaultBrowser,
    Import,
    ToggleUiDevtools,
    ReloadUi,
    ToggleQuitWarning,
    CheckForUpdates,
    ResetOnboarding,
    OpenPeekTab,
    ClosePeek,
    ShowVisualiser,
}

impl FixedCommand {
    /// Wire, menu and database identifier for this command.
    pub const fn id(self) -> &'static str {
        match self {
            FixedCommand::NewWindow => "new-window",
            FixedCommand::NewIncognitoWindow => "new-incognito-window",
            FixedCommand::NewMiniWren => "new-mini-wren",
            FixedCommand::NewTab => "new-tab",
            FixedCommand::OpenCommandBar => "open-command-bar",
            FixedCommand::OpenAsTab => "open-as-tab",
            FixedCommand::CloseTab => "close-tab",
            FixedCommand::CloseWindow => "close-window",
            FixedCommand::CopyUrl => "copy-url",
            FixedCommand::DuplicateTab => "duplicate-tab",
            FixedCommand::MoveTabUp => "move-tab-up",
            FixedCommand::MoveTabDown => "move-tab-down",
            FixedCommand::MoveTabLeft => "move-tab-left",
            FixedCommand::MoveTabRight => "move-tab-right",
            FixedCommand::MoveTabToRowAbove => "move-tab-to-row-above",
            FixedCommand::MoveTabToRowBelow => "move-tab-to-row-below",
            FixedCommand::SelectNextTab => "select-next-tab",
            FixedCommand::SelectPreviousTab => "select-previous-tab",
            FixedCommand::WidenPage => "widen-page",
            FixedCommand::NarrowPage => "narrow-page",
            FixedCommand::Back => "back",
            FixedCommand::ToggleSidebar => "toggle-sidebar",
            FixedCommand::ToggleAddressBar => "toggle-address-bar",
            FixedCommand::ToggleFullScreen => "toggle-full-screen",
            FixedCommand::Quit => "quit",
            FixedCommand::ShowLibrary => "show-library",
            FixedCommand::ShowDownloads => "show-downloads",
            FixedCommand::ShowSpaces => "show-spaces",
            FixedCommand::ManageExtensions => "manage-extensions",
            FixedCommand::ShowSettings => "show-settings",
            FixedCommand::SetDefaultBrowser => "set-default-browser",
            FixedCommand::Import => "import",
            FixedCommand::ToggleUiDevtools => "toggle-ui-devtools",
            FixedCommand::ReloadUi => "reload-ui",
            FixedCommand::ToggleQuitWarning => "toggle-quit-warning",
            FixedCommand::CheckForUpdates => "check-for-updates",
            FixedCommand::ResetOnboarding => "reset-onboarding",
            FixedCommand::OpenPeekTab => "open-peek-tab",
            FixedCommand::ClosePeek => "close-peek",
            FixedCommand::ShowVisualiser => "show-visualiser",
        }
    }

    /// Parses a wire or menu ID into a fixed command.
    pub fn from_id(id: &str) -> Option<FixedCommand> {
        Some(match id {
            "new-window" => FixedCommand::NewWindow,
            "new-incognito-window" => FixedCommand::NewIncognitoWindow,
            "new-mini-wren" => FixedCommand::NewMiniWren,
            "new-tab" => FixedCommand::NewTab,
            "open-command-bar" => FixedCommand::OpenCommandBar,
            "open-as-tab" => FixedCommand::OpenAsTab,
            "close-tab" => FixedCommand::CloseTab,
            "close-window" => FixedCommand::CloseWindow,
            "copy-url" => FixedCommand::CopyUrl,
            "duplicate-tab" => FixedCommand::DuplicateTab,
            "move-tab-up" => FixedCommand::MoveTabUp,
            "move-tab-down" => FixedCommand::MoveTabDown,
            "move-tab-left" => FixedCommand::MoveTabLeft,
            "move-tab-right" => FixedCommand::MoveTabRight,
            "move-tab-to-row-above" => FixedCommand::MoveTabToRowAbove,
            "move-tab-to-row-below" => FixedCommand::MoveTabToRowBelow,
            "select-next-tab" => FixedCommand::SelectNextTab,
            "select-previous-tab" => FixedCommand::SelectPreviousTab,
            "widen-page" => FixedCommand::WidenPage,
            "narrow-page" => FixedCommand::NarrowPage,
            "back" => FixedCommand::Back,
            "toggle-sidebar" => FixedCommand::ToggleSidebar,
            "toggle-address-bar" => FixedCommand::ToggleAddressBar,
            "toggle-full-screen" => FixedCommand::ToggleFullScreen,
            "quit" => FixedCommand::Quit,
            "show-library" => FixedCommand::ShowLibrary,
            "show-downloads" => FixedCommand::ShowDownloads,
            "show-spaces" => FixedCommand::ShowSpaces,
            "manage-extensions" => FixedCommand::ManageExtensions,
            "show-settings" => FixedCommand::ShowSettings,
            "set-default-browser" => FixedCommand::SetDefaultBrowser,
            "import" => FixedCommand::Import,
            "toggle-ui-devtools" => FixedCommand::ToggleUiDevtools,
            "reload-ui" => FixedCommand::ReloadUi,
            "toggle-quit-warning" => FixedCommand::ToggleQuitWarning,
            "check-for-updates" => FixedCommand::CheckForUpdates,
            "reset-onboarding" => FixedCommand::ResetOnboarding,
            "open-peek-tab" => FixedCommand::OpenPeekTab,
            "close-peek" => FixedCommand::ClosePeek,
            "show-visualiser" => FixedCommand::ShowVisualiser,
            _ => return None,
        })
    }
}

/// Any app command delivered from the main menu, popup menu or shortcut list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AppCommand {
    Fixed(FixedCommand),
    Space(SpaceId),
    /// 1-based favourite slot (1 to 9).
    Favorite(usize),
}

impl AppCommand {
    /// Parses a command ID string from Wren Runtime or a menu item.
    pub fn from_id(id: &str) -> Option<AppCommand> {
        if let Some(fixed) = FixedCommand::from_id(id) {
            return Some(AppCommand::Fixed(fixed));
        }
        if let Some(space) = id.strip_prefix(SPACE_PREFIX).and_then(|s| s.parse().ok()) {
            return Some(AppCommand::Space(space));
        }
        if let Some(number) = id
            .strip_prefix(FAVORITE_PREFIX)
            .and_then(|s| s.parse::<usize>().ok())
        {
            return Some(AppCommand::Favorite(number));
        }
        None
    }
}

/// The menu item ID for switching to `space`.
pub fn space_item(id: SpaceId) -> String {
    format!("{SPACE_PREFIX}{id}")
}

/// The shortcut action ID for opening 1-based favourite slot `number`.
pub fn favorite_item(number: usize) -> String {
    format!("{FAVORITE_PREFIX}{number}")
}

#[cfg(test)]
pub(crate) mod tests {
    use std::collections::HashSet;

    use super::*;

    pub(crate) const ALL_FIXED: [FixedCommand; 40] = [
        FixedCommand::NewWindow,
        FixedCommand::NewIncognitoWindow,
        FixedCommand::NewMiniWren,
        FixedCommand::NewTab,
        FixedCommand::OpenCommandBar,
        FixedCommand::OpenAsTab,
        FixedCommand::CloseTab,
        FixedCommand::CloseWindow,
        FixedCommand::CopyUrl,
        FixedCommand::DuplicateTab,
        FixedCommand::MoveTabUp,
        FixedCommand::MoveTabDown,
        FixedCommand::MoveTabLeft,
        FixedCommand::MoveTabRight,
        FixedCommand::MoveTabToRowAbove,
        FixedCommand::MoveTabToRowBelow,
        FixedCommand::SelectNextTab,
        FixedCommand::SelectPreviousTab,
        FixedCommand::WidenPage,
        FixedCommand::NarrowPage,
        FixedCommand::Back,
        FixedCommand::ToggleSidebar,
        FixedCommand::ToggleAddressBar,
        FixedCommand::ToggleFullScreen,
        FixedCommand::Quit,
        FixedCommand::ShowLibrary,
        FixedCommand::ShowDownloads,
        FixedCommand::ShowSpaces,
        FixedCommand::ManageExtensions,
        FixedCommand::ShowSettings,
        FixedCommand::SetDefaultBrowser,
        FixedCommand::Import,
        FixedCommand::ToggleUiDevtools,
        FixedCommand::ReloadUi,
        FixedCommand::ToggleQuitWarning,
        FixedCommand::CheckForUpdates,
        FixedCommand::ResetOnboarding,
        FixedCommand::OpenPeekTab,
        FixedCommand::ClosePeek,
        FixedCommand::ShowVisualiser,
    ];

    #[test]
    fn fixed_commands_round_trip_with_unique_ids() {
        let mut seen = HashSet::new();
        for command in ALL_FIXED {
            let id = command.id();
            assert!(seen.insert(id), "duplicate command ID {id}");
            assert_eq!(FixedCommand::from_id(id), Some(command));
            assert_eq!(AppCommand::from_id(id), Some(AppCommand::Fixed(command)));
        }
    }

    #[test]
    fn dynamic_space_and_favorite_commands_round_trip() {
        assert_eq!(
            AppCommand::from_id(&space_item(42)),
            Some(AppCommand::Space(42))
        );
        assert_eq!(
            AppCommand::from_id(&favorite_item(3)),
            Some(AppCommand::Favorite(3))
        );
        assert_eq!(AppCommand::from_id("space:not-a-number"), None);
        assert_eq!(AppCommand::from_id("unknown-command"), None);
    }
}
