// The user's settings, as the app keeps them, which every window reads and
// the Settings window changes, and whether Wren is the default browser,
// which the Settings window shows beside them and the Library's card offers
// to change.

import { useEffect, useState } from "react";
import {
  type AddressBar,
  type ArchiveAfter,
  type Channel,
  type DefaultBrowser,
  defaultBrowser,
  type FavoritesPerRow,
  follow,
  hasApp,
  type LayoutMode,
  type LinksFromApps,
  type QuitWarning,
  type Settings,
  settings,
  type SettingsChange
} from "@/ipc";
import { strings } from "@/strings";
import { logFailure, logFailureThen } from "@/utils/log";

/** The app's own (db/settings.rs). */
export const DEFAULT_ARCHIVE_AFTER: ArchiveAfter = "12h";

/** The app's own (db/settings.rs). */
export const DEFAULT_FAVORITES_PER_ROW: FavoritesPerRow = "auto";

/** The app's own (db/settings.rs). */
export const DEFAULT_LAYOUT_MODE: LayoutMode = "vertical";

/** The app's own (db/settings.rs). */
export const DEFAULT_LINKS_FROM_APPS: LinksFromApps = "miniWren";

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

export const updateChannels: { id: Exclude<Channel, "dev">; label: string }[] = [
  { id: "stable", label: strings.settings.updateChannel.stable },
  { id: "beta", label: strings.settings.updateChannel.beta }
];

export type SettingsState = ReturnType<typeof useSettings>;

/**
 * The user's settings, read as the page mounts and followed as they change,
 * here or in another window. Once `ready`, the controls can show the saved
 * values (`read`) or the defaults if the first read failed. `update` shows a
 * change at once. If the app can't keep it, it reads the settings again.
 */
export function useSettings() {
  const [shown, setShown] = useState<Settings>({
    archiveAfter: DEFAULT_ARCHIVE_AFTER,
    favoritesTipDismissed: false,
    favoritesPerRow: DEFAULT_FAVORITES_PER_ROW,
    defaultBrowserCardDismissed: false,
    automaticUpdates: true,
    betaUpdates: false,
    channel: "dev",
    shareUsageData: true,
    blockAdsInNewProfiles: true,
    passwordManager: true,
    autofill: true,
    layoutMode: DEFAULT_LAYOUT_MODE,
    windowMargins: true,
    autoHideTopBar: false,
    windowRadiusOffset: 0,
    addressBar: "sidebar",
    matchPageColour: true,
    askBeforeProfileMove: true,
    autoPictureInPicture: true,
    linksFromApps: DEFAULT_LINKS_FROM_APPS
  });
  const [status, setStatus] = useState<"loading" | "read" | "failed">(hasApp ? "loading" : "read");
  const show = (values: Settings | null) => {
    if (!values) {
      setStatus((status) => (status === "loading" ? "failed" : status));
      return;
    }
    setShown(values);
    setStatus("read");
  };
  useEffect(() => {
    if (!hasApp) return;
    return follow(readSettings, settings.onChanged, show);
  }, []);
  const update = (change: SettingsChange) => {
    setShown((shown) => ({ ...shown, ...change }));
    if (hasApp) settings.update(change).catch(logFailureThen(readSettings)).then(show);
  };
  return { values: shown, read: status === "read", ready: status !== "loading", update };
}

const readSettings = () => settings.get().catch(logFailureThen(() => null));

/**
 * Whether Wren is the default browser, asked as the page mounts and followed
 * as it changes; null until macOS says. `set` asks the user to make it so.
 */
export function useDefaultBrowser() {
  const [shown, setShown] = useState<DefaultBrowser | null>(null);
  useEffect(() => {
    if (!hasApp) return;
    return follow(defaultBrowser.get, defaultBrowser.onChanged, setShown);
  }, []);
  const set = () => {
    if (hasApp) defaultBrowser.set().then(setShown, logFailure);
  };
  return { state: shown, set };
}

export type QuitWarningState = ReturnType<typeof useQuitWarning>;

const UNSUPPORTED_QUIT_WARNING: QuitWarning = { supported: false, on: false, managed: false };

/** The same warning the app menu toggles and Always Quit turns off. */
export function useQuitWarning() {
  const [state, show] = useState<QuitWarning | null>(hasApp ? null : { supported: true, on: true, managed: false });
  useEffect(() => {
    if (!hasApp) return;
    // A failed lookup must not leave the Settings window waiting to open.
    return follow(
      () => settings.quitWarning().catch(logFailureThen(() => UNSUPPORTED_QUIT_WARNING)),
      settings.onQuitWarningChanged,
      show
    );
  }, []);
  const set = (on: boolean) => {
    if (hasApp) settings.setQuitWarning(on).catch(logFailure);
    else show({ supported: true, on, managed: false });
  };
  return { state, set };
}
