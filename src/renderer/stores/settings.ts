// The user's settings, as the app keeps them, which every window reads and
// the Settings window changes, and whether Wren is the default browser,
// which the Settings window shows beside them and the Library's card offers
// to change.

import { useEffect, useState } from "react";
import {
  type DefaultBrowser,
  defaultBrowser,
  follow,
  hasApp,
  type Settings,
  settings,
  type SettingsChange
} from "@/ipc";
import { logFailure, logFailureThen } from "@/utils/log";
import { kept, useKept } from "./app-value";

/** The app's own (db/settings.rs), but that it has betas on in Wren Beta. */
export const DEFAULT_SETTINGS: Settings = {
  archiveAfter: "12h",
  unloadAfter: "off",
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
  linksFromApps: "miniWren",
  tabSwitcher: "visual"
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

/**
 * Whether Wren is the default browser, asked as the page mounts and followed
 * as it changes; null until macOS says. `set` asks the user to make it so, and is done once they have answered.
 */
export function useDefaultBrowser() {
  const [shown, setShown] = useState<DefaultBrowser | null>(null);
  useEffect(() => {
    if (!hasApp) return;
    return follow(defaultBrowser.get, defaultBrowser.onChanged, setShown);
  }, []);
  const set = async () => {
    if (hasApp) await defaultBrowser.set().then(setShown, logFailure);
  };
  return { state: shown, set };
}
