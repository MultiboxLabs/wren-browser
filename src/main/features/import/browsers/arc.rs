// A Chromium-based browser that keeps spaces: Chromium's engine, and its
// sidebar, `StorableSidebar.json` beside its `User Data`. Its profiles are
// fewer than Chromium's: it keeps a hidden one of its own
// (`__ARC_SYSTEM_PROFILE`), and a profile no space points at is one its UI
// no longer shows. A space synced from another computer names that computer's
// profile, so only a space of this computer's counts; macOS preferences say
// which computer this is (`machineID`), and Windows infers it from locally
// present profile folders.
//
// The sidebar's `spaces` and `items` alternate an ID with what it names. A
// space has a title, its profile, an icon and a theme, and its pinned
// tabs' container; an item is a tab, a folder (`list`), a split, or a
// container, with its children in order. `topAppsContainerIDs` alternates a
// profile with the container of its favourites. Which folders are open is
// each window's, in `StorableWindows.json`: `expandedItems` alternates an
// item with how it shows, open or "peeked" (closed, showing its tab in use).
// A folder open in any window comes over open.

use std::collections::{HashMap, HashSet};
use std::fs;

use serde_json::Value;

use crate::features::import::data::{
    Look, Pin, PinPage, Space, SpaceIcon, Spaces, UNNAMED_FOLDER, UNNAMED_SPACE, is_page, name_or,
    split_ratio,
};
use crate::features::import::engines::chromium::Chromium;
use crate::features::import::source::{About, Engine, ReadError, Source, SourceProfile};
use crate::platform;

/// What its UI calls the profile it starts with.
const DEFAULT_PROFILE: &str = "Default";

/// The name it gives its own hidden profile, and any like it.
const OWN_PROFILE_PREFIX: &str = "__ARC_";

pub struct Arc {
    chromium: Chromium,
}

impl Arc {
    pub const fn new(chromium: Chromium) -> Arc {
        Arc { chromium }
    }

    fn sidebar(&self) -> Result<Sidebar, ReadError> {
        let root = self.chromium.root();
        let file = root.with_file_name("StorableSidebar.json");
        let json: Value = serde_json::from_str(&fs::read_to_string(file)?)?;
        let this_machine = this_machine(self.about().app);
        let mut sidebar = Sidebar::from_json(&json, this_machine.as_deref(), |folder| {
            root.join(folder).is_dir()
        });
        // Without its windows, every folder comes over closed.
        let windows = root.with_file_name("StorableWindows.json");
        if let Ok(windows) = fs::read_to_string(windows)
            && let Ok(windows) = serde_json::from_str(&windows)
        {
            sidebar.open_folders = open_folders(&windows);
        }
        Ok(sidebar)
    }
}

// The folders open in any of its windows.
fn open_folders(windows: &Value) -> HashSet<String> {
    windows["windows"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|window| window["expandedItems"].as_array())
        .flat_map(|items| items.chunks(2))
        .filter_map(|pair| match pair {
            [id, how] if how.get("peeked").is_none() => id.as_str().map(str::to_owned),
            _ => None,
        })
        .collect()
}

// This computer's machine ID, when macOS preferences keep it.
fn this_machine(app: &str) -> Option<String> {
    platform::macos_app_preferences(app)?["machineID"]
        .as_str()
        .map(str::to_owned)
}

impl Source for Arc {
    fn about(&self) -> &About {
        Source::about(&self.chromium)
    }

    fn engine(&self) -> &dyn Engine {
        &self.chromium
    }

    fn profiles(&self) -> Result<Vec<SourceProfile>, ReadError> {
        let sidebar = self.sidebar()?;
        Ok(Engine::profiles(&self.chromium)?
            .into_iter()
            .filter(|profile| {
                !profile.name.starts_with(OWN_PROFILE_PREFIX)
                    && sidebar.profiles.contains(&profile.id)
            })
            .map(|mut profile| {
                // Its UI names the profile it starts with "Default", not
                // Chromium's "Person 1".
                if profile.default_name {
                    profile.name = DEFAULT_PROFILE.into();
                    profile.default_name = false;
                }
                profile
            })
            .collect())
    }

    fn keeps_spaces(&self) -> bool {
        true
    }

    fn spaces(&self, profile: &SourceProfile) -> Result<Spaces, ReadError> {
        Ok(self.sidebar()?.spaces_of(&profile.id))
    }
}

/// The sidebar, as far as bringing it over goes.
pub struct Sidebar {
    /// The profiles this computer's spaces point at, by folder.
    pub profiles: HashSet<String>,
    // Each space with its profile's folder, in order.
    spaces: Vec<(String, Value)>,
    // Each profile's favourites' container.
    favorites: Vec<(String, String)>,
    items: HashMap<String, Value>,
    /// The folders open in a window, by ID.
    pub open_folders: HashSet<String>,
}

impl Sidebar {
    pub fn from_json(
        json: &Value,
        this_machine: Option<&str>,
        local_folder: impl Fn(&str) -> bool,
    ) -> Sidebar {
        let containers = json["sidebar"]["containers"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        let container = containers
            .chunks(2)
            .find_map(|pair| match pair {
                [kind, container] if kind.get("global").is_some() => Some(container.clone()),
                _ => None,
            })
            .unwrap_or_default();
        let objects = |key: &str| -> Vec<Value> {
            container[key]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|value| value.is_object())
                .cloned()
                .collect()
        };
        let items = objects("items")
            .into_iter()
            .filter_map(|item| Some((item["id"].as_str()?.to_owned(), item)))
            .collect();
        // Every space's profile, and the favourites' owners: which machine each
        // is of, to infer this one's where preferences don't name it (Windows).
        let owners: Vec<(Value, Option<String>)> = container["topAppsContainerIDs"]
            .as_array()
            .map(|list| {
                list.chunks(2)
                    .filter_map(|pair| {
                        Some((
                            pair.first()?.clone(),
                            pair.get(1)?.as_str().map(str::to_owned),
                        ))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let space_objects = objects("spaces");
        let this_machine = this_machine.map(str::to_owned).or_else(|| {
            // Prefer machines whose custom profile folders actually exist on
            // this computer, breaking ties deterministically by count then ID.
            let mut scores: HashMap<String, (usize, usize)> = HashMap::new();
            for reference in owners
                .iter()
                .map(|(owner, _)| owner)
                .chain(space_objects.iter().map(|space| &space["profile"]))
            {
                if let Some((folder, Some(machine))) = profile_of(reference) {
                    let entry = scores.entry(machine).or_default();
                    if local_folder(&folder) {
                        entry.0 += 1;
                    }
                    entry.1 += 1;
                }
            }
            scores
                .into_iter()
                .max_by(|(a_id, a_score), (b_id, b_score)| {
                    a_score.cmp(b_score).then_with(|| b_id.cmp(a_id))
                })
                .map(|(machine, _)| machine)
        });
        // A profile counts if it is this machine's.
        let ours = |reference: &Value| -> Option<String> {
            let (folder, machine) = profile_of(reference)?;
            match (machine, &this_machine) {
                (Some(machine), Some(this_machine)) if machine != *this_machine => None,
                _ => Some(folder),
            }
        };
        let spaces: Vec<(String, Value)> = space_objects
            .into_iter()
            .filter_map(|space| Some((ours(&space["profile"])?, space)))
            .collect();
        let favorites = owners
            .iter()
            .filter_map(|(owner, container)| Some((ours(owner)?, container.clone()?)))
            .collect();
        Sidebar {
            profiles: spaces.iter().map(|(folder, _)| folder.clone()).collect(),
            spaces,
            favorites,
            items,
            open_folders: HashSet::new(),
        }
    }

    /// The spaces of the profile in folder `profile`, with their pins, and
    /// its favourites.
    pub fn spaces_of(&self, profile: &str) -> Spaces {
        let favorites = self
            .favorites
            .iter()
            .filter(|(folder, _)| folder == profile)
            .flat_map(|(_, container)| self.children(container, &mut HashSet::new()))
            .collect();
        let spaces = self
            .spaces
            .iter()
            .filter(|(folder, _)| folder == profile)
            .map(|(_, space)| Space {
                name: name_or(space["title"].as_str(), UNNAMED_SPACE),
                icon: icon(&space["customInfo"]["iconType"]),
                look: look(&space["customInfo"]["windowTheme"]),
                pins: pinned_container(space)
                    .map(|container| self.children(container, &mut HashSet::new()))
                    .unwrap_or_default(),
            })
            .collect();
        Spaces { favorites, spaces }
    }

    // The pins in the item `id`, in order.
    fn children<'a>(&'a self, id: &'a str, visited: &mut HashSet<&'a str>) -> Vec<Pin> {
        if !visited.insert(id) {
            return Vec::new();
        }
        let Some(item) = self.items.get(id) else {
            return Vec::new();
        };
        item["childrenIds"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|child| self.items.get(child.as_str()?))
            .flat_map(|child| self.pins(child, visited))
            .collect()
    }

    // An item as pins: a tab or a folder is one; a split of two is one, and
    // of more, its tabs.
    fn pins<'a>(&'a self, item: &'a Value, visited: &mut HashSet<&'a str>) -> Vec<Pin> {
        let data = &item["data"];
        if let Some(page) = page(item) {
            return vec![Pin::Tab(page)];
        }
        if data.get("list").is_some() {
            let id = item["id"].as_str().unwrap_or_default();
            if visited.contains(id) {
                return Vec::new();
            }
            return vec![Pin::Folder {
                name: name_or(item["title"].as_str(), UNNAMED_FOLDER),
                pins: self.children(id, visited),
                open: self.open_folders.contains(id),
            }];
        }
        if let Some(split) = data.get("splitView") {
            let pages: Vec<PinPage> = item["childrenIds"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|child| page(self.items.get(child.as_str()?)?))
                .collect();
            let widths: Vec<f64> = split["itemWidthFactors"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_f64)
                .collect();
            return Pin::from_split_pages(
                pages,
                split["layoutOrientation"].as_str() == Some("vertical"),
                split_ratio(&widths),
            );
        }
        Vec::new()
    }
}

/// A profile reference's folder, and the computer it is of:
/// `{ "default": true }` is `Default`'s, of any computer.
pub fn profile_of(reference: &Value) -> Option<(String, Option<String>)> {
    if reference.get("default").is_some() {
        return Some(("Default".into(), None));
    }
    let custom = &reference["custom"]["_0"];
    let folder = custom["directoryBasename"].as_str()?;
    Some((
        folder.to_owned(),
        custom["machineID"].as_str().map(str::to_owned),
    ))
}

fn page(item: &Value) -> Option<PinPage> {
    let tab = item["data"].get("tab")?;
    let url = tab["savedURL"].as_str().filter(|url| is_page(url))?;
    // Its own title is the user's name for it, and none if they gave it
    // none.
    Some(PinPage::new(
        tab["savedTitle"].as_str(),
        item["title"].as_str(),
        url,
    ))
}

// The container its pinned tabs are in: after "pinned" in its list.
fn pinned_container(space: &Value) -> Option<&str> {
    let ids = space["containerIDs"].as_array()?;
    let at = ids.iter().position(|id| id.as_str() == Some("pinned"))?;
    ids.get(at + 1)?.as_str()
}

fn icon(kind: &Value) -> SpaceIcon {
    if let Some(emoji) = kind["emoji_v2"].as_str().or(kind["emoji"].as_str()) {
        return SpaceIcon::Emoji(emoji.to_owned());
    }
    match kind["icon"].as_str() {
        Some(name) => SpaceIcon::Named(name.to_owned()),
        None => SpaceIcon::None,
    }
}

// How its theme draws it: a single colour, as it was picked, with its
// intensity, grain and light or dark. A theme of another kind gives its
// palette's mid tone, as near as Wren comes to it.
fn look(theme: &Value) -> Look {
    let background = &theme["background"]["single"]["_0"];
    let dark = match background["contentOverBackgroundAppearance"].as_str() {
        Some("dark") => Some(true),
        Some("light") => Some(false),
        _ => None,
    };
    let single = &background["style"]["color"]["_0"]["blendedSingleColor"]["_0"];
    let modifiers = &single["modifiers"];
    match colour(&single["color"]) {
        Some(colour) => Look {
            colours: vec![colour],
            dark,
            intensity: modifiers["intensityFactor"].as_f64(),
            noise: modifiers["noiseFactor"].as_f64().unwrap_or(0.0),
        },
        None => Look {
            colours: colour(&theme["primaryColorPalette"]["midTone"])
                .into_iter()
                .collect(),
            ..Look::default()
        },
    }
}

// A colour in extended sRGB, as it keeps them.
fn colour(colour: &Value) -> Option<[f64; 3]> {
    let part = |name: &str| colour[name].as_f64().filter(|value| value.is_finite());
    Some([part("red")?, part("green")?, part("blue")?])
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn sidebar() -> Value {
        let custom = |folder: &str, machine: &str| json!({ "custom": { "_0": { "directoryBasename": folder, "machineID": machine } } });
        json!({ "sidebar": { "containers": [ { "global": {} }, {
            "spaces": [
                "s1", { "id": "s1", "title": "Home", "profile": { "default": true },
                        "containerIDs": ["pinned", "p1", "unpinned", "u1"],
                        "customInfo": { "iconType": { "emoji_v2": "🏠" },
                                        "windowTheme": { "background": { "single": { "_0": {
                                            "contentOverBackgroundAppearance": "dark",
                                            "style": { "color": { "_0": { "blendedSingleColor": { "_0": {
                                                "color": { "red": 0.4, "green": -0.01, "blue": 1.04 },
                                                "modifiers": { "intensityFactor": 0.6, "noiseFactor": 0.25 } } } } } } } } },
                                        "primaryColorPalette": { "midTone": { "red": 0.7, "green": 0.6, "blue": 1.0 } } } } },
                "s2", { "id": "s2", "title": "School", "profile": custom("Profile 1", "this"),
                        "containerIDs": ["pinned", "p2", "unpinned", "u2"], "customInfo": { "iconType": { "icon": "book" } } },
                "s3", { "id": "s3", "title": "Elsewhere", "profile": custom("Profile 2", "other"),
                        "containerIDs": ["pinned", "p3", "unpinned", "u3"] },
            ],
            "topAppsContainerIDs": [ { "default": true }, "f1", custom("Profile 4", "this"), "f4" ],
            "items": [
                "p1", { "id": "p1", "childrenIds": ["t1", "l1", "v1"], "data": { "itemContainer": {} } },
                "t1", { "id": "t1", "title": null, "childrenIds": [], "data": { "tab": { "savedURL": "https://a.example/", "savedTitle": "A" } } },
                "l1", { "id": "l1", "title": "Folder", "childrenIds": ["t2"], "data": { "list": {} } },
                "t2", { "id": "t2", "title": "Mine", "childrenIds": [], "data": { "tab": { "savedURL": "https://b.example/", "savedTitle": "B" } } },
                "v1", { "id": "v1", "childrenIds": ["t3", "t4"], "data": { "splitView": { "layoutOrientation": "horizontal", "itemWidthFactors": [3.0, 1.0] } } },
                "t3", { "id": "t3", "childrenIds": [], "data": { "tab": { "savedURL": "https://c.example/", "savedTitle": "C" } } },
                "t4", { "id": "t4", "childrenIds": [], "data": { "tab": { "savedURL": "https://d.example/", "savedTitle": "D" } } },
                "f1", { "id": "f1", "childrenIds": ["t1"], "data": { "itemContainer": {} } },
            ],
        } ] } })
    }

    #[test]
    fn only_this_machines_profiles_with_spaces_are_real() {
        let sidebar = Sidebar::from_json(&sidebar(), Some("this"), |_| true);
        let mut profiles: Vec<_> = sidebar.profiles.iter().cloned().collect();
        profiles.sort();
        // Profile 2 is another computer's; Profile 4 has favourites but no space.
        assert_eq!(profiles, ["Default", "Profile 1"]);
    }

    #[test]
    fn infers_machine_id_from_local_profile_folders_without_preferences() {
        // Without macOS preferences (Windows), prefer the machine whose custom
        // profile folder exists locally over a synced machine with more entries.
        let sidebar = Sidebar::from_json(&sidebar(), None, |folder| folder == "Profile 2");
        let mut profiles: Vec<_> = sidebar.profiles.iter().cloned().collect();
        profiles.sort();
        assert_eq!(profiles, ["Default", "Profile 2"]);
    }

    #[test]
    fn skips_little_arc_containers_before_global() {
        let mut json = sidebar();
        let containers = json["sidebar"]["containers"].as_array_mut().unwrap();
        let little_kind = json!({ "littleBrowser": { "_0": "little-1" } });
        let little_body = json!({
            "spaces": ["ls1", { "id": "ls1", "title": "Little", "profile": { "default": true } }],
            "items": [],
        });
        containers.insert(0, little_body);
        containers.insert(0, little_kind);

        let sidebar = Sidebar::from_json(&json, Some("this"), |_| true);
        let spaces = sidebar.spaces_of("Default");
        assert_eq!(spaces.spaces.len(), 1);
        assert_eq!(spaces.spaces[0].name, "Home");
    }

    #[test]
    fn brings_spaces_with_their_pins() {
        let mut sidebar = Sidebar::from_json(&sidebar(), Some("this"), |_| true);
        sidebar.open_folders = open_folders(&json!({ "windows": [
            { "expandedItems": ["l1", { "expanded": {} }, "l9", { "peeked": { "_0": ["t1"] } }] },
        ] }));
        assert_eq!(sidebar.open_folders, HashSet::from(["l1".to_owned()]));
        let spaces = sidebar.spaces_of("Default");
        assert_eq!(spaces.favorites.len(), 1);
        let home = &spaces.spaces[0];
        assert_eq!(
            (home.name.as_str(), &home.icon),
            ("Home", &SpaceIcon::Emoji("🏠".into()))
        );
        // The colour picked, not its palette's.
        assert_eq!(
            home.look,
            Look {
                colours: vec![[0.4, -0.01, 1.04]],
                dark: Some(true),
                intensity: Some(0.6),
                noise: 0.25,
            }
        );
        // A favourite, then a tab, a folder of one and a split.
        assert_eq!(spaces.count().pins, 4);
        assert!(
            matches!(&home.pins[1], Pin::Folder { name, pins, open: true } if name == "Folder" && pins.len() == 1)
        );
        // A tab the user named keeps the name, over its page's title.
        let Pin::Folder { pins, .. } = &home.pins[1] else {
            unreachable!()
        };
        assert!(matches!(&pins[0], Pin::Tab(page)
            if page.title == "B" && page.name.as_deref() == Some("Mine")));
        assert!(matches!(&home.pins[0], Pin::Tab(page) if page.name.is_none()));
        assert!(
            matches!(&home.pins[2], Pin::Split { ratio, stacked: false, .. } if (*ratio - 0.75).abs() < 1e-9)
        );
    }

    #[test]
    fn stops_on_cyclic_folders() {
        let json = json!({ "sidebar": { "containers": [ { "global": {} }, {
            "spaces": [
                "s1", { "id": "s1", "title": "Loop", "profile": { "default": true },
                        "containerIDs": ["pinned", "p1"] },
            ],
            "items": [
                "p1", { "id": "p1", "childrenIds": ["l1"], "data": { "itemContainer": {} } },
                "l1", { "id": "l1", "title": "A", "childrenIds": ["l2", "t1"], "data": { "list": {} } },
                "l2", { "id": "l2", "title": "B", "childrenIds": ["l1"], "data": { "list": {} } },
                "t1", { "id": "t1", "childrenIds": [], "data": { "tab": { "savedURL": "https://a.example/", "savedTitle": "A" } } },
            ],
        } ] } });
        let sidebar = Sidebar::from_json(&json, Some("this"), |_| true);
        let spaces = sidebar.spaces_of("Default");
        assert_eq!(spaces.count().pins, 1);
    }
}
