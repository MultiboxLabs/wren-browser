// What each setting with a choice can be, as its menu names them.

import type {
  AddressBar,
  ArchiveAfter,
  Channel,
  FavoritesPerRow,
  LayoutMode,
  LinksFromApps,
  TabSwitcherMode,
  UnloadAfter
} from "@/ipc";
import { strings } from "@/strings";

/** How a browser window can be laid out, as the menu names each. */
export const layoutModeOptions: { id: LayoutMode; label: string }[] = [
  { id: "vertical", label: strings.settings.layoutMode.vertical },
  { id: "stack", label: strings.settings.layoutMode.stack }
];

/** Where the page's address can show, as the previews in Appearance name each place. */
export const addressBarOptions: { id: AddressBar; label: string }[] = [
  { id: "sidebar", label: strings.settings.addressBar.sidebar },
  { id: "top", label: strings.settings.addressBar.abovePage }
];

/** How many favourites a row can be set to hold, as the menu names each. */
export const favoritesPerRowOptions: { id: FavoritesPerRow; label: string }[] = [
  { id: "auto", label: strings.settings.favouritesPerRow.auto },
  { id: "3", label: strings.settings.favouritesPerRow.count({ count: 3 }) },
  { id: "4", label: strings.settings.favouritesPerRow.count({ count: 4 }) },
  { id: "5", label: strings.settings.favouritesPerRow.count({ count: 5 }) }
];

/** Where a link from another app can open, as the menu names each place. */
export const linksFromAppsOptions: { id: LinksFromApps; label: string }[] = [
  { id: "miniWren", label: strings.settings.openUrlsIn.miniWren },
  { id: "tab", label: strings.settings.openUrlsIn.newTab }
];

/** How long a tab can go unused before it is archived, as the menu names each. */
export const archiveAfterOptions: { id: ArchiveAfter; label: string }[] = [
  { id: "12h", label: strings.settings.archiveTabsAfter.hours12 },
  { id: "24h", label: strings.settings.archiveTabsAfter.hours24 },
  { id: "7d", label: strings.settings.archiveTabsAfter.days7 },
  { id: "30d", label: strings.settings.archiveTabsAfter.days30 }
];

/** How long a tab can go unused before it unloads, as the menu names each. */
export const unloadAfterOptions: { id: UnloadAfter; label: string }[] = [
  { id: "off", label: strings.settings.unloadTabsAfter.off },
  { id: "5m", label: strings.settings.unloadTabsAfter.minutes5 },
  { id: "15m", label: strings.settings.unloadTabsAfter.minutes15 },
  { id: "30m", label: strings.settings.unloadTabsAfter.minutes30 },
  { id: "45m", label: strings.settings.unloadTabsAfter.minutes45 },
  { id: "1h", label: strings.settings.unloadTabsAfter.hour1 },
  { id: "3h", label: strings.settings.unloadTabsAfter.hours3 },
  { id: "5h", label: strings.settings.unloadTabsAfter.hours5 }
];

/** How the tab switcher's keys can switch tabs, as the menu names each. */
export const tabSwitcherOptions: { id: TabSwitcherMode; label: string }[] = [
  { id: "visual", label: strings.settings.tabSwitcher.visual },
  { id: "classic", label: strings.settings.tabSwitcher.classic }
];

export const updateChannels: { id: Exclude<Channel, "dev">; label: string }[] = [
  { id: "stable", label: strings.settings.updateChannel.stable },
  { id: "beta", label: strings.settings.updateChannel.beta }
];
