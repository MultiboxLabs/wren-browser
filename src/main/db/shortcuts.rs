// The keys the user gives the commands Settings' Shortcuts pane lists, and
// who gets each when a site uses it too (shortcuts/ does what follows). Only
// what differs from a command's default is kept, under the settings table's
// `shortcuts` key, as a map from the command's ID to its change. A command
// the app no longer has is passed by as it is read.

use std::borrow::Cow;
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::Db;

const KEY: &str = "shortcuts";

/// A key and the modifiers held with it, as Wren Runtime's shortcut list
/// names them (WrenKeyboard.h): `key` is one character, a letter in lower
/// case, or a key's name, such as "ArrowUp" or "F5", and `primary` is ⌘ on
/// the Mac and Ctrl elsewhere. The page writes them the same way.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Keys {
    pub key: Cow<'static, str>,
    #[serde(default)]
    pub primary: bool,
    #[serde(default)]
    pub shift: bool,
    #[serde(default)]
    pub alt: bool,
    /// The Mac's ⌃, which `primary` is elsewhere.
    #[serde(default)]
    pub control: bool,
}

impl Keys {
    /// `key` with no modifier held; the others add one each, so a table can
    /// write ⇧⌘N as `Keys::new("n").shift().primary()`.
    pub const fn new(key: &'static str) -> Keys {
        Keys {
            key: Cow::Borrowed(key),
            primary: false,
            shift: false,
            alt: false,
            control: false,
        }
    }

    pub const fn primary(mut self) -> Keys {
        self.primary = true;
        self
    }

    pub const fn shift(mut self) -> Keys {
        self.shift = true;
        self
    }

    pub const fn alt(mut self) -> Keys {
        self.alt = true;
        self
    }

    pub const fn control(mut self) -> Keys {
        self.control = true;
        self
    }
}

/// Who gets a command's key when a site uses it too: the site, which may
/// keep it from Wren, or Wren, which keeps it from the site.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Preference {
    Site,
    Wren,
}

/// What the user changed of one command. What it leaves out is the
/// command's default.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortcutChange {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keys: Option<ChosenKeys>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preference: Option<Preference>,
}

/// The keys chosen for a command in place of its default's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ChosenKeys {
    /// The user took its key away.
    None,
    Keys(Keys),
}

/// Every command's change, by the command's ID.
pub type ShortcutChanges = BTreeMap<String, ShortcutChange>;

impl Db {
    /// What the user changed of the commands' keys, or nothing if it was
    /// never set or can't be read.
    pub fn shortcut_changes(&self) -> Result<ShortcutChanges, String> {
        Ok(self.setting(KEY)?.unwrap_or_default())
    }
}
