// Each setting has a row of its own, with its value in JSON. A missing
// or unreadable value takes the setting's default, except whether usage data
// is shared, which is off unless the user's choice is known (`knows_usage_choice`).

use std::collections::HashMap;
use std::time::Duration;

use rusqlite::{OptionalExtension, params};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{Db, sql};
use crate::app::channel::Channel;

// Auto-Hide Window Top Bar's row, named from when only Windows had that bar:
// under another name, a choice already made would be lost.
const AUTO_HIDE_TOP_BAR: &str = "windowsAutoHideTopbar";

const LAYOUT_MODE: &str = "layoutMode";
const SHARE_USAGE_DATA: &str = "shareUsageData";

/// Declares the settings, each once, with its type, its default and the row it
/// is in: `Settings`, `SettingsChange`, and how both are read and written.
macro_rules! settings {
    ($(
        $(#[doc = $doc:literal])*
        $name:ident: $type:ty = $default:expr, in $row:expr;
    )*) => {
        /// Every setting, as the page has them.
        #[derive(Clone, Copy, Debug, PartialEq, Serialize, TS)]
        #[serde(rename_all = "camelCase")]
        pub struct Settings {
            $(
                $(#[doc = $doc])*
                pub $name: $type,
            )*
            /// The installed build's channel, independent of the updates the
            /// user wants. It is no setting, and has no row.
            pub channel: Channel,
        }

        impl Default for Settings {
            fn default() -> Self {
                Settings {
                    $($name: $default,)*
                    channel: Channel::current(),
                }
            }
        }

        impl Settings {
            // Each from its row, or its default.
            fn from_rows(rows: &HashMap<String, String>) -> Settings {
                let defaults = Settings::default();
                Settings {
                    $($name: read(rows, $row).unwrap_or(defaults.$name),)*
                    channel: defaults.channel,
                }
            }
        }

        /// What a change sets; each it leaves out stays as it is.
        #[derive(Clone, Copy, Debug, Default, Deserialize, TS)]
        #[serde(rename_all = "camelCase")]
        #[ts(optional_fields)]
        pub struct SettingsChange {
            $(pub $name: Option<$type>,)*
        }

        impl SettingsChange {
            fn write(&self, conn: &rusqlite::Connection) -> Result<(), String> {
                $(
                    if let Some(value) = &self.$name {
                        set(conn, $row, value)?;
                    }
                )*
                Ok(())
            }
        }
    };
}

settings! {
    archive_after: ArchiveAfter = ArchiveAfter::default(), in "archiveAfter";
    /// Tabs left unused this long unload (tabs/unload.rs).
    unload_after: UnloadAfter = UnloadAfter::default(), in "unloadAfter";
    /// The user closed the box that shows where favourites go while there
    /// are none.
    favorites_tip_dismissed: bool = false, in "favoritesTipDismissed";
    /// How many favourites the sidebar puts in a row
    /// (features/sidebar/favorites.tsx).
    favorites_per_row: FavoritesPerRow = FavoritesPerRow::default(), in "favoritesPerRow";
    /// The user closed the card under the Library's list that offers to
    /// make Wren the default browser.
    default_browser_card_dismissed: bool = false, in "defaultBrowserCardDismissed";
    /// New versions of Wren download by themselves, to install as it
    /// restarts or quits.
    automatic_updates: bool = true, in "automaticUpdates";
    /// Wren takes beta versions too. On by default in a Beta build.
    beta_updates: bool = Channel::current() == Channel::Beta, in "betaUpdates";
    /// Wren sends which of its features are used, and its crashes
    /// (analytics/).
    share_usage_data: bool = true, in SHARE_USAGE_DATA;
    /// The ad blocker starts on in a profile made from now on; each
    /// profile's is the user's to turn on or off after
    /// (extensions/ad_block.rs).
    block_ads_in_new_profiles: bool = true, in "blockAdsInNewProfiles";
    /// Chromium's password manager is on in every profile; off, it saves,
    /// fills and suggests no password (profiles/filling.rs).
    password_manager: bool = true, in "passwordManager";
    /// Chromium's autofill is on in every profile; off, it saves, fills and
    /// suggests no address, payment method or value typed before
    /// (profiles/filling.rs).
    autofill: bool = true, in "autofill";
    /// How a browser window is laid out. In a stack, it has no sidebar, and
    /// has a top bar (pages/ui/browser-window.tsx).
    layout_mode: LayoutMode = LayoutMode::default(), in LAYOUT_MODE;
    /// A gap is left round the page, between it and the window's edges; off,
    /// the page fills the window (pages/ui/view-area.tsx).
    window_margins: bool = true, in "windowMargins";
    /// The window's top bar hides until its top edge is pointed at, and its
    /// buttons but the window's own are in the sidebar (features/window/window-buttons.ts).
    /// Settings shows it only where the window has that bar: in a stack, and
    /// on Windows.
    auto_hide_top_bar: bool = false, in AUTO_HIDE_TOP_BAR;
    /// How much rounder, in CSS pixels, the window's corners are than Wren
    /// expects on this platform, or less round below 0. The page's corners
    /// follow it (features/window/window-corner.ts).
    window_radius_offset: i8 = 0, in "windowRadiusOffset";
    /// Where the page's address shows: atop the sidebar, or atop the page,
    /// in its card (features/tab-view/tab-slot.tsx). In a stack it is always
    /// atop the page (features/address/address-bar.ts).
    address_bar: AddressBar = AddressBar::default(), in "addressBar";
    /// The address bar atop the page takes the colour along the page's top
    /// (tabs/top_colour.rs); off, it has the space's light or dark look.
    match_page_colour: bool = true, in "matchPageColour";
    /// Wren asks before tabs go to another profile's space, where they are
    /// made again without their history (sidebar/items/crossing.rs).
    ask_before_profile_move: bool = true, in "askBeforeProfileMove";
    /// A video being watched plays in Picture in Picture while its page is out
    /// of sight (tabs/auto_pip.rs).
    auto_picture_in_picture: bool = true, in "autoPictureInPicture";
    /// Where a link from another app opens (windows/open_urls.rs).
    links_from_apps: LinksFromApps = LinksFromApps::default(), in "linksFromApps";
    /// What the tab switcher's keys do (features/tab_switcher.rs).
    tab_switcher: TabSwitcherMode = TabSwitcherMode::default(), in "tabSwitcher";
}

/// How a browser window is laid out: with its tabs in the sidebar, or as a
/// stack, with their icons in a narrow strip.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum LayoutMode {
    #[default]
    Vertical,
    Stack,
}

/// Where the page's address shows, and Chromium's bubbles hang off: atop the
/// sidebar, or atop the page (each side's, in a split).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum AddressBar {
    #[default]
    Sidebar,
    Top,
}

/// Where a link from another app opens: in a Mini Wren of its own, or in a
/// new tab of the window the user browses in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum LinksFromApps {
    #[default]
    MiniWren,
    Tab,
}

/// What the tab switcher's keys do. Visual shows the tabs used last, to choose
/// one as the key's modifier is let go. Classic goes straight to the next tab
/// or the one before, in the order the window lists them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum TabSwitcherMode {
    #[default]
    Visual,
    Classic,
}

/// How many favourites go in a row of the sidebar: as many as its width has
/// room for, or a number of the user's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub enum FavoritesPerRow {
    #[default]
    #[serde(rename = "auto")]
    Auto,
    #[serde(rename = "3")]
    Three,
    #[serde(rename = "4")]
    Four,
    #[serde(rename = "5")]
    Five,
}

/// How long a tab goes unused before it is archived.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub enum ArchiveAfter {
    #[default]
    #[serde(rename = "12h")]
    TwelveHours,
    #[serde(rename = "24h")]
    TwentyFourHours,
    #[serde(rename = "7d")]
    SevenDays,
    #[serde(rename = "30d")]
    ThirtyDays,
}

impl ArchiveAfter {
    pub fn duration(self) -> Duration {
        const HOUR: u64 = 60 * 60;
        Duration::from_secs(match self {
            ArchiveAfter::TwelveHours => 12 * HOUR,
            ArchiveAfter::TwentyFourHours => 24 * HOUR,
            ArchiveAfter::SevenDays => 7 * 24 * HOUR,
            ArchiveAfter::ThirtyDays => 30 * 24 * HOUR,
        })
    }
}

/// How long a tab goes unused before it unloads, if it does by itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
pub enum UnloadAfter {
    #[default]
    #[serde(rename = "off")]
    Off,
    #[serde(rename = "5m")]
    FiveMinutes,
    #[serde(rename = "15m")]
    FifteenMinutes,
    #[serde(rename = "30m")]
    ThirtyMinutes,
    #[serde(rename = "45m")]
    FortyFiveMinutes,
    #[serde(rename = "1h")]
    OneHour,
    #[serde(rename = "3h")]
    ThreeHours,
    #[serde(rename = "5h")]
    FiveHours,
}

impl UnloadAfter {
    /// None while it is off.
    pub fn duration(self) -> Option<Duration> {
        const MINUTE: u64 = 60;
        let minutes = match self {
            UnloadAfter::Off => return None,
            UnloadAfter::FiveMinutes => 5,
            UnloadAfter::FifteenMinutes => 15,
            UnloadAfter::ThirtyMinutes => 30,
            UnloadAfter::FortyFiveMinutes => 45,
            UnloadAfter::OneHour => 60,
            UnloadAfter::ThreeHours => 3 * 60,
            UnloadAfter::FiveHours => 5 * 60,
        };
        Some(Duration::from_secs(minutes * MINUTE))
    }
}

impl Db {
    /// How browser windows are laid out, without reading every setting.
    pub fn layout_mode(&self) -> LayoutMode {
        self.setting(LAYOUT_MODE)
            .unwrap_or_else(|error| {
                eprintln!("Wren could not read the layout mode: {error}");
                None
            })
            .unwrap_or_default()
    }

    pub fn settings(&self) -> Result<Settings, String> {
        let mut query = self
            .conn
            .prepare("SELECT key, value FROM settings")
            .map_err(sql)?;
        let rows: HashMap<String, String> = query
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .and_then(|rows| rows.collect())
            .map_err(sql)?;
        let settings = Settings::from_rows(&rows);
        Ok(Settings {
            share_usage_data: settings.share_usage_data && self.knows_usage_choice(&rows),
            ..settings
        })
    }

    // Whether the user's choice to share usage data, or that they made none, can
    // be told from `rows`. They may have turned it off in a value that doesn't
    // parse, or in the file an in-memory fallback stands in for.
    fn knows_usage_choice(&self, rows: &HashMap<String, String>) -> bool {
        match rows.contains_key(SHARE_USAGE_DATA) {
            true => read::<bool>(rows, SHARE_USAGE_DATA).is_some(),
            false => !self.fell_back(),
        }
    }

    /// Sets what `change` has, and answers with every setting as it is now.
    pub fn update_settings(&self, change: SettingsChange) -> Result<Settings, String> {
        let transaction = self.conn.unchecked_transaction().map_err(sql)?;
        change.write(&transaction)?;
        transaction.commit().map_err(sql)?;
        self.settings()
    }

    /// Notes that `version` runs, and answers with the one that ran before,
    /// if it was another; the first run has none before it. The page never
    /// sees it. A second call in a run would answer none, so `State::new`
    /// makes the one call and hands on the answer.
    pub fn note_version(&self, version: &str) -> Result<Option<String>, String> {
        let last: Option<String> = self.setting("lastVersion")?;
        if last.as_deref() == Some(version) {
            return Ok(None);
        }
        set(&self.conn, "lastVersion", &version)?;
        Ok(last)
    }

    // A setting's value, or none if it was never set or can't be read.
    pub(super) fn setting<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>, String> {
        get(&self.conn, key)
    }

    // Takes a setting back to never having been set.
    pub(super) fn forget(&self, key: &str) -> Result<(), String> {
        self.conn
            .execute("DELETE FROM settings WHERE key = ?1", [key])
            .map(drop)
            .map_err(sql)
    }
}

fn parse_setting<T: DeserializeOwned>(key: &str, json: &str) -> Option<T> {
    match serde_json::from_str(json) {
        Ok(value) => Some(value),
        Err(error) => {
            eprintln!("Wren could not read setting `{key}`: {error}");
            None
        }
    }
}

// The value of `row`, or none if it was never set or can't be read.
fn read<T: DeserializeOwned>(rows: &HashMap<String, String>, row: &str) -> Option<T> {
    parse_setting(row, rows.get(row)?)
}

// A setting's value in `conn`, or none if it was never set or can't be read.
pub(super) fn get<T: DeserializeOwned>(
    conn: &rusqlite::Connection,
    key: &str,
) -> Result<Option<T>, String> {
    // Kept prepared: the layout mode is read as any tab changes
    // (features/windows/layout.rs).
    let json: Option<String> = conn
        .prepare_cached("SELECT value FROM settings WHERE key = ?1")
        .and_then(|mut query| query.query_row([key], |row| row.get(0)).optional())
        .map_err(sql)?;
    Ok(json.and_then(|json| parse_setting(key, &json)))
}

pub(super) fn set(
    conn: &rusqlite::Connection,
    key: &str,
    value: &impl Serialize,
) -> Result<(), String> {
    let json = serde_json::to_string(value).map_err(|error| error.to_string())?;
    conn.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)
         ON CONFLICT (key) DO UPDATE SET value = excluded.value",
        params![key, json],
    )
    .map(drop)
    .map_err(sql)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{Cause, Source, test_db as db};

    #[test]
    fn update_channel_follows_the_build_until_the_user_chooses() {
        let db = db();
        let channel = Channel::current();
        assert_eq!(
            db.settings().unwrap().beta_updates,
            channel == Channel::Beta
        );
        for beta in [true, false] {
            let settings = db
                .update_settings(SettingsChange {
                    beta_updates: Some(beta),
                    ..SettingsChange::default()
                })
                .unwrap();
            assert_eq!(settings.channel, channel);
            assert_eq!(settings.beta_updates, beta);
            assert!(settings.automatic_updates);
        }
    }

    #[test]
    fn unload_after_is_off_until_a_time_is_chosen() {
        let db = db();
        assert_eq!(db.settings().unwrap().unload_after.duration(), None);
        let change = SettingsChange {
            unload_after: Some(UnloadAfter::FortyFiveMinutes),
            ..SettingsChange::default()
        };
        db.update_settings(change).unwrap();
        assert_eq!(
            db.settings().unwrap().unload_after.duration(),
            Some(Duration::from_secs(45 * 60))
        );
    }

    #[test]
    fn keeps_what_is_set_and_defaults_the_rest() {
        let db = db();
        assert_eq!(db.settings().unwrap(), Settings::default());
        let change = SettingsChange {
            archive_after: Some(ArchiveAfter::SevenDays),
            ..SettingsChange::default()
        };
        let settings = db.update_settings(change).unwrap();
        assert_eq!(settings.archive_after, ArchiveAfter::SevenDays);
        assert!(!settings.favorites_tip_dismissed);
        let change = SettingsChange {
            favorites_tip_dismissed: Some(true),
            ..SettingsChange::default()
        };
        assert!(db.update_settings(change).unwrap().favorites_tip_dismissed);
        // The default browser's card is put away apart from the tip.
        assert!(!settings.default_browser_card_dismissed);
        let change = SettingsChange {
            default_browser_card_dismissed: Some(true),
            ..SettingsChange::default()
        };
        assert!(
            db.update_settings(change)
                .unwrap()
                .default_browser_card_dismissed
        );
        // Updates are automatic until turned off.
        assert!(settings.automatic_updates);
        let change = SettingsChange {
            automatic_updates: Some(false),
            ..SettingsChange::default()
        };
        assert!(!db.update_settings(change).unwrap().automatic_updates);
        // Usage data is shared until turned off.
        assert!(settings.share_usage_data);
        let change = SettingsChange {
            share_usage_data: Some(false),
            ..SettingsChange::default()
        };
        assert!(!db.update_settings(change).unwrap().share_usage_data);
        // New profiles block ads until turned off.
        assert!(settings.block_ads_in_new_profiles);
        let change = SettingsChange {
            block_ads_in_new_profiles: Some(false),
            ..SettingsChange::default()
        };
        assert!(
            !db.update_settings(change)
                .unwrap()
                .block_ads_in_new_profiles
        );
        // The password manager is on until turned off.
        assert!(settings.password_manager);
        let change = SettingsChange {
            password_manager: Some(false),
            ..SettingsChange::default()
        };
        assert!(!db.update_settings(change).unwrap().password_manager);
        // So is autofill.
        assert!(settings.autofill);
        let change = SettingsChange {
            autofill: Some(false),
            ..SettingsChange::default()
        };
        assert!(!db.update_settings(change).unwrap().autofill);
        // The layout is vertical until changed, and the page sends its name.
        assert_eq!(settings.layout_mode, LayoutMode::Vertical);
        let change: SettingsChange = serde_json::from_str(r#"{"layoutMode":"stack"}"#).unwrap();
        assert_eq!(
            db.update_settings(change).unwrap().layout_mode,
            LayoutMode::Stack
        );
        // The window's top bar stays until set to hide.
        assert!(!settings.auto_hide_top_bar);
        let change = SettingsChange {
            auto_hide_top_bar: Some(true),
            ..SettingsChange::default()
        };
        assert!(db.update_settings(change).unwrap().auto_hide_top_bar);
        // The window's corners are as expected until adjusted, either way.
        assert_eq!(settings.window_radius_offset, 0);
        let change = SettingsChange {
            window_radius_offset: Some(-6),
            ..SettingsChange::default()
        };
        assert_eq!(db.update_settings(change).unwrap().window_radius_offset, -6);
        // The address is atop the sidebar until moved.
        assert_eq!(settings.address_bar, AddressBar::Sidebar);
        let change = SettingsChange {
            address_bar: Some(AddressBar::Top),
            ..SettingsChange::default()
        };
        assert_eq!(
            db.update_settings(change).unwrap().address_bar,
            AddressBar::Top
        );
        // Atop the page, it matches the page until turned off.
        assert!(settings.match_page_colour);
        let change = SettingsChange {
            match_page_colour: Some(false),
            ..SettingsChange::default()
        };
        assert!(!db.update_settings(change).unwrap().match_page_colour);
        // Links from other apps open in Mini Wren until changed.
        assert_eq!(settings.links_from_apps, LinksFromApps::MiniWren);
        let change = SettingsChange {
            links_from_apps: Some(LinksFromApps::Tab),
            ..SettingsChange::default()
        };
        assert_eq!(
            db.update_settings(change).unwrap().links_from_apps,
            LinksFromApps::Tab
        );
        // The tab switcher is the visual one until changed.
        assert_eq!(settings.tab_switcher, TabSwitcherMode::Visual);
        let change: SettingsChange = serde_json::from_str(r#"{"tabSwitcher":"classic"}"#).unwrap();
        assert_eq!(
            db.update_settings(change).unwrap().tab_switcher,
            TabSwitcherMode::Classic
        );
        // Favourites fit the sidebar's width until given a number, which
        // the page sends and reads as a string.
        assert_eq!(settings.favorites_per_row, FavoritesPerRow::Auto);
        let change: SettingsChange = serde_json::from_str(r#"{"favoritesPerRow":"3"}"#).unwrap();
        assert_eq!(
            db.update_settings(change).unwrap().favorites_per_row,
            FavoritesPerRow::Three
        );
        // A change that sets nothing changes nothing.
        let settings = db.update_settings(SettingsChange::default()).unwrap();
        assert_eq!(settings.archive_after, ArchiveAfter::SevenDays);
        assert!(settings.favorites_tip_dismissed);
    }

    #[test]
    fn tells_of_a_new_version_once() {
        let db = db();
        assert_eq!(db.note_version("1.0.0").unwrap(), None);
        assert_eq!(db.note_version("1.0.0").unwrap(), None);
        assert_eq!(db.note_version("1.1.0").unwrap().as_deref(), Some("1.0.0"));
        assert_eq!(db.note_version("1.1.0").unwrap(), None);
    }

    #[test]
    fn shares_no_usage_data_unless_the_choice_is_known() {
        let mut db = db();
        assert!(db.settings().unwrap().share_usage_data);
        set(&db.conn, SHARE_USAGE_DATA, &"garbled").unwrap();
        assert!(!db.settings().unwrap().share_usage_data);

        // The file's choice is unknown while memory stands in for it, and
        // changing another setting does not turn it on.
        db.forget(SHARE_USAGE_DATA).unwrap();
        db.source = Source::Memory {
            cause: Cause::Failed,
            data: Default::default(),
        };
        assert!(!db.settings().unwrap().share_usage_data);
        let change = SettingsChange {
            autofill: Some(false),
            ..SettingsChange::default()
        };
        assert!(!db.update_settings(change).unwrap().share_usage_data);
        // Turned on in that run, it is the user's own choice.
        let change = SettingsChange {
            share_usage_data: Some(true),
            ..SettingsChange::default()
        };
        assert!(db.update_settings(change).unwrap().share_usage_data);
    }

    #[test]
    fn a_value_it_cannot_read_is_the_default() {
        let db = db();
        db.conn
            .execute(
                "INSERT INTO settings (key, value) VALUES ('archiveAfter', '\"1y\"')",
                [],
            )
            .unwrap();
        assert_eq!(
            db.settings().unwrap().archive_after,
            ArchiveAfter::TwelveHours
        );
    }
}
