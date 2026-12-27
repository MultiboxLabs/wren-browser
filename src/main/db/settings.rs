// Each setting has a row of its own, with its value in JSON. A missing
// or unreadable value takes the setting's default, except whether usage data
// is shared, which is off unless the user's choice is known (`shares_usage`).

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

const SHARE_USAGE_DATA: &str = "shareUsageData";

/// Every setting, as the page has them.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub archive_after: ArchiveAfter,
    /// The user closed the box that shows where favourites go while there
    /// are none.
    pub favorites_tip_dismissed: bool,
    /// How many favourites the sidebar puts in a row
    /// (components/sidebar/favorites.tsx).
    pub favorites_per_row: FavoritesPerRow,
    /// The user closed the card under the Library's list that offers to
    /// make Wren the default browser.
    pub default_browser_card_dismissed: bool,
    /// New versions of Wren download by themselves, to install as it
    /// restarts or quits.
    pub automatic_updates: bool,
    /// Wren takes beta versions too. On by default in a Beta build.
    pub beta_updates: bool,
    /// The installed build's channel, independent of the updates the user wants.
    pub channel: Channel,
    /// Wren sends which of its features are used, and its crashes
    /// (analytics/).
    pub share_usage_data: bool,
    /// The ad blocker starts on in a profile made from now on; each
    /// profile's is the user's to turn on or off after
    /// (extensions/ad_block.rs).
    pub block_ads_in_new_profiles: bool,
    /// Chromium's password manager is on in every profile; off, it saves,
    /// fills and suggests no password (profiles/filling.rs).
    pub password_manager: bool,
    /// Chromium's autofill is on in every profile; off, it saves, fills and
    /// suggests no address, payment method or value typed before
    /// (profiles/filling.rs).
    pub autofill: bool,
    /// How a browser window is laid out. In a stack, it has no sidebar, and
    /// has a top bar (pages/ui/browser-window.tsx).
    pub layout_mode: LayoutMode,
    /// A gap is left round the page, between it and the window's edges; off,
    /// the page fills the window (pages/ui/view-area.tsx).
    pub window_margins: bool,
    /// The window's top bar hides until its top edge is pointed at, and its
    /// buttons but the window's own are in the sidebar (state/window-buttons.ts).
    /// Settings shows it only where the window has that bar: in a stack, and
    /// on Windows.
    pub auto_hide_top_bar: bool,
    /// How much rounder, in CSS pixels, the window's corners are than Wren
    /// expects on this platform, or less round below 0. The page's corners
    /// follow it (state/window-corner.ts).
    pub window_radius_offset: i8,
    /// Where the page's address shows: atop the sidebar, or atop the page,
    /// in its card (components/tab-view/tab-slot.tsx). In a stack it is always
    /// atop the page (state/address-bar.ts).
    pub address_bar: AddressBar,
    /// The address bar atop the page takes the colour along the page's top
    /// (tabs/top_colour.rs); off, it has the space's light or dark look.
    pub match_page_colour: bool,
    /// Wren asks before tabs go to another profile's space, where they are
    /// made again without their history (sidebar/items/crossing.rs).
    pub ask_before_profile_move: bool,
    /// A video being watched plays in Picture in Picture while its page is out
    /// of sight (tabs/auto_pip.rs).
    pub auto_picture_in_picture: bool,
    /// Where a link from another app opens (windows/open_urls.rs).
    pub links_from_apps: LinksFromApps,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            archive_after: ArchiveAfter::default(),
            favorites_tip_dismissed: false,
            favorites_per_row: FavoritesPerRow::default(),
            default_browser_card_dismissed: false,
            automatic_updates: true,
            beta_updates: Channel::current() == Channel::Beta,
            channel: Channel::current(),
            share_usage_data: true,
            block_ads_in_new_profiles: true,
            password_manager: true,
            autofill: true,
            layout_mode: LayoutMode::default(),
            window_margins: true,
            auto_hide_top_bar: false,
            window_radius_offset: 0,
            address_bar: AddressBar::default(),
            match_page_colour: true,
            ask_before_profile_move: true,
            auto_picture_in_picture: true,
            links_from_apps: LinksFromApps::default(),
        }
    }
}

/// What a change sets; each it leaves out stays as it is.
#[derive(Clone, Copy, Debug, Default, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields)]
pub struct SettingsChange {
    pub archive_after: Option<ArchiveAfter>,
    pub favorites_tip_dismissed: Option<bool>,
    pub favorites_per_row: Option<FavoritesPerRow>,
    pub default_browser_card_dismissed: Option<bool>,
    pub automatic_updates: Option<bool>,
    pub beta_updates: Option<bool>,
    pub share_usage_data: Option<bool>,
    pub block_ads_in_new_profiles: Option<bool>,
    pub password_manager: Option<bool>,
    pub autofill: Option<bool>,
    pub layout_mode: Option<LayoutMode>,
    pub window_margins: Option<bool>,
    pub auto_hide_top_bar: Option<bool>,
    pub window_radius_offset: Option<i8>,
    pub address_bar: Option<AddressBar>,
    pub match_page_colour: Option<bool>,
    pub ask_before_profile_move: Option<bool>,
    pub auto_picture_in_picture: Option<bool>,
    pub links_from_apps: Option<LinksFromApps>,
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

impl Db {
    /// How browser windows are laid out, without reading every setting.
    pub fn layout_mode(&self) -> LayoutMode {
        self.setting("layoutMode")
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
        let mut rows: HashMap<String, String> = query
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .and_then(|rows| rows.collect())
            .map_err(sql)?;
        let defaults = Settings::default();
        Ok(Settings {
            archive_after: take(&mut rows, "archiveAfter", defaults.archive_after),
            favorites_tip_dismissed: take(
                &mut rows,
                "favoritesTipDismissed",
                defaults.favorites_tip_dismissed,
            ),
            favorites_per_row: take(&mut rows, "favoritesPerRow", defaults.favorites_per_row),
            default_browser_card_dismissed: take(
                &mut rows,
                "defaultBrowserCardDismissed",
                defaults.default_browser_card_dismissed,
            ),
            automatic_updates: take(&mut rows, "automaticUpdates", defaults.automatic_updates),
            beta_updates: take(&mut rows, "betaUpdates", defaults.beta_updates),
            channel: defaults.channel,
            share_usage_data: shares_usage(
                rows.remove(SHARE_USAGE_DATA).as_deref(),
                self.fell_back(),
                defaults.share_usage_data,
            ),
            block_ads_in_new_profiles: take(
                &mut rows,
                "blockAdsInNewProfiles",
                defaults.block_ads_in_new_profiles,
            ),
            password_manager: take(&mut rows, "passwordManager", defaults.password_manager),
            autofill: take(&mut rows, "autofill", defaults.autofill),
            layout_mode: take(&mut rows, "layoutMode", defaults.layout_mode),
            window_margins: take(&mut rows, "windowMargins", defaults.window_margins),
            auto_hide_top_bar: take(&mut rows, AUTO_HIDE_TOP_BAR, defaults.auto_hide_top_bar),
            window_radius_offset: take(
                &mut rows,
                "windowRadiusOffset",
                defaults.window_radius_offset,
            ),
            address_bar: take(&mut rows, "addressBar", defaults.address_bar),
            match_page_colour: take(&mut rows, "matchPageColour", defaults.match_page_colour),
            ask_before_profile_move: take(
                &mut rows,
                "askBeforeProfileMove",
                defaults.ask_before_profile_move,
            ),
            auto_picture_in_picture: take(
                &mut rows,
                "autoPictureInPicture",
                defaults.auto_picture_in_picture,
            ),
            links_from_apps: take(&mut rows, "linksFromApps", defaults.links_from_apps),
        })
    }

    /// Sets what `change` has, and answers with every setting as it is now.
    pub fn update_settings(&self, change: SettingsChange) -> Result<Settings, String> {
        let SettingsChange {
            archive_after,
            favorites_tip_dismissed,
            favorites_per_row,
            default_browser_card_dismissed,
            automatic_updates,
            beta_updates,
            share_usage_data,
            block_ads_in_new_profiles,
            password_manager,
            autofill,
            layout_mode,
            window_margins,
            auto_hide_top_bar,
            window_radius_offset,
            address_bar,
            match_page_colour,
            ask_before_profile_move,
            auto_picture_in_picture,
            links_from_apps,
        } = change;
        let transaction = self.conn.unchecked_transaction().map_err(sql)?;
        set_if(&transaction, "archiveAfter", &archive_after)?;
        set_if(
            &transaction,
            "favoritesTipDismissed",
            &favorites_tip_dismissed,
        )?;
        set_if(&transaction, "favoritesPerRow", &favorites_per_row)?;
        set_if(
            &transaction,
            "defaultBrowserCardDismissed",
            &default_browser_card_dismissed,
        )?;
        set_if(&transaction, "automaticUpdates", &automatic_updates)?;
        set_if(&transaction, "betaUpdates", &beta_updates)?;
        set_if(&transaction, SHARE_USAGE_DATA, &share_usage_data)?;
        set_if(
            &transaction,
            "blockAdsInNewProfiles",
            &block_ads_in_new_profiles,
        )?;
        set_if(&transaction, "passwordManager", &password_manager)?;
        set_if(&transaction, "autofill", &autofill)?;
        set_if(&transaction, "layoutMode", &layout_mode)?;
        set_if(&transaction, "windowMargins", &window_margins)?;
        set_if(&transaction, AUTO_HIDE_TOP_BAR, &auto_hide_top_bar)?;
        set_if(&transaction, "windowRadiusOffset", &window_radius_offset)?;
        set_if(&transaction, "addressBar", &address_bar)?;
        set_if(&transaction, "matchPageColour", &match_page_colour)?;
        set_if(
            &transaction,
            "askBeforeProfileMove",
            &ask_before_profile_move,
        )?;
        set_if(
            &transaction,
            "autoPictureInPicture",
            &auto_picture_in_picture,
        )?;
        set_if(&transaction, "linksFromApps", &links_from_apps)?;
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

fn take<T: DeserializeOwned>(map: &mut HashMap<String, String>, key: &str, default: T) -> T {
    map.remove(key)
        .and_then(|json| parse_setting(key, &json))
        .unwrap_or(default)
}

// Whether usage data is shared, from its row's value. The user may have turned
// it off where that can't be read, in a value that doesn't parse or in the
// file an in-memory fallback stands in for, so it is off there. Only a row
// known to be missing takes the default.
fn shares_usage(saved: Option<&str>, fell_back: bool, default: bool) -> bool {
    match saved {
        Some(json) => parse_setting(SHARE_USAGE_DATA, json).unwrap_or(false),
        None => default && !fell_back,
    }
}

fn set_if<T: Serialize>(
    conn: &rusqlite::Connection,
    key: &str,
    value: &Option<T>,
) -> Result<(), String> {
    match value {
        Some(value) => set(conn, key, value),
        None => Ok(()),
    }
}

// A setting's value in `conn`, or none if it was never set or can't be read.
pub(super) fn get<T: DeserializeOwned>(
    conn: &rusqlite::Connection,
    key: &str,
) -> Result<Option<T>, String> {
    let json: Option<String> = conn
        .query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| {
            row.get(0)
        })
        .optional()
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
