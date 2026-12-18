import type {
  AppChannel,
  DbAddressBar,
  DbArchiveAfter,
  DbLinksFromApps,
  DbSettings,
  DbSettingsChange,
  SettingsLink,
  SettingsQuitWarning,
  SettingsVersions
} from "./types.generated";

/** How long a tab goes unused before it is archived. */
export type ArchiveAfter = DbArchiveAfter;

/** Where the page's address shows: atop the sidebar, or atop the page. */
export type AddressBar = DbAddressBar;

/** Where a link from another app opens: in a Mini Wren of its own, or in a new tab of the window in front. */
export type LinksFromApps = DbLinksFromApps;

/** The app's release channel, the build's own. */
export type Channel = AppChannel;

/** The user's settings, as the app keeps them. */
export type Settings = DbSettings;

/** The running app and the framework it loaded, for About. */
export type Versions = SettingsVersions;

export type { SettingsLink };

export type QuitWarning = SettingsQuitWarning;

export const settings = {
  versions: () => wren.invoke<Versions>("settings.versions"),
  quitWarning: () => wren.invoke<QuitWarning>("settings.quitWarning"),
  setQuitWarning: (on: boolean) => wren.invoke<null>("settings.setQuitWarning", on),
  onQuitWarningChanged: (listener: (warning: QuitWarning) => void) =>
    wren.on<QuitWarning>("settings.quitWarningChanged", listener),
  get: () => wren.invoke<Settings>("settings.get"),
  /** Sets what is given, and answers with every setting as it is now. */
  update: (change: Partial<DbSettingsChange>) => wren.invoke<Settings>("settings.update", change),
  /** A setting changed, in this window or another. */
  onChanged: (listener: (settings: Settings) => void) => wren.on<Settings>("settings.changed", listener),
  /** Opens the Settings window, or brings it forward (a browser window's page). */
  showWindow: () => wren.invoke<null>("settings.showWindow"),
  /** Opens a destination from the Settings window in a browser tab. */
  openLink: (link: SettingsLink) => wren.invoke<null>("settings.openLink", link)
};
