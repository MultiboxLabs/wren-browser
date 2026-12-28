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
import { kept, useKept } from "./app-value";

/** The app's own (db/settings.rs), but that it has betas on in Wren Beta. */
export const DEFAULT_SETTINGS: Settings = {
  archiveAfter: "12h",
  favoritesTipDismissed: false,
  favoritesPerRow: "auto",
  defaultBrowserCardDismissed: false,
  automaticUpdates: true,
  betaUpdates: false,
  channel: "dev",
  shareUsageData: true,
  blockAdsInNewProfiles: true,
  passwordManager: true,
  autofill: true,
  layoutMode: "vertical",
  windowMargins: true,
  autoHideTopBar: false,
  windowRadiusOffset: 0,
  addressBar: "sidebar",
  matchPageColour: true,
  askBeforeProfileMove: true,
  autoPictureInPicture: true,
  linksFromApps: "miniWren"
};

/**
 * The settings, and whether the app has said them: "loading" until it has,
 * and "failed" if it couldn't, with the defaults in `values` until then.
 */
type Shown = { values: Settings; status: "loading" | "read" | "failed" };

/**
 * The settings as this page has them: read once, followed as they change,
 * here or in another window, and changed by `update`, which shows a change at
 * once. What the app says while a change is on its way may be from before it,
 * as a slider sends many in a row, so the change stays on top until it is
 * answered. One the app can't keep goes, and the settings are read again.
 */
export function settingsStore(app = hasApp, calls: Pick<typeof settings, "get" | "onChanged" | "update"> = settings) {
  const read = () => calls.get().catch(logFailureThen(() => null));
  let said: Shown = {
    values: DEFAULT_SETTINGS,
    status: app ? "loading" : "read"
  };
  let changes: SettingsChange[] = [];
  const shown = kept<Shown>(said);
  const show = () => shown.set({ ...said, values: Object.assign({}, said.values, ...changes) });
  // A later read that fails leaves what was read before.
  const hear = (values: Settings | null) => {
    if (values) said = { values, status: "read" };
    else if (said.status === "loading") said = { ...said, status: "failed" };
    show();
  };
  let following = !app;
  const subscribe = (listener: () => void) => {
    if (!following) {
      following = true;
      follow<Settings | null>(read, calls.onChanged, hear);
    }
    return shown.subscribe(listener);
  };
  const update = (change: SettingsChange) => {
    if (!app) return hear({ ...said.values, ...change });
    changes = [...changes, change];
    show();
    calls
      .update(change)
      .catch(logFailureThen(read))
      .then((values) => {
        changes = changes.filter((each) => each !== change);
        hear(values);
      });
  };
  return { ...shown, subscribe, update };
}

const store = settingsStore();

export type SettingsState = ReturnType<typeof useSettings>;

/**
 * Every setting, for what shows or changes them. Once `ready`, the controls
 * can show the saved values (`read`), or the defaults if they couldn't be
 * read. `update` shows a change at once.
 */
export function useSettings() {
  const { values, status } = useKept(store);
  return { values, read: status === "read", ready: status !== "loading", update: store.update };
}

/**
 * One setting, for what follows it, such as the window's layout, and is drawn
 * again only as it changes: undefined until the app says, and the default
 * with no app or if it couldn't say.
 */
export const useSetting = <K extends keyof Settings>(key: K): Settings[K] | undefined =>
  useKept(store, ({ values, status }) => (status === "loading" ? undefined : values[key]));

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
