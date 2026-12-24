/** How long a tab goes unused before it is archived. */
export type ArchiveAfter = "12h" | "24h" | "7d" | "30d";

/** How many favourites go in a row of the sidebar: `auto`, as many as its width has room for. */
export type FavoritesPerRow = "auto" | "3" | "4" | "5";

/** How a browser window is laid out: with its tabs in the sidebar, or as a stack, with their icons in a narrow strip. */
export type LayoutMode = "vertical" | "stack";

/** Where the page's address shows: atop the sidebar, or atop the page. */
export type AddressBar = "sidebar" | "top";

/** Where a link from another app opens: in a Mini Wren of its own, or in a new tab of the window in front. */
export type LinksFromApps = "miniWren" | "tab";

/** The app's release channel, the build's own. */
export type Channel = "stable" | "beta" | "dev";

/** The user's settings, as the app keeps them. */
export type Settings = {
  archiveAfter: ArchiveAfter;
  /** The user closed the box that shows where favourites go while there are none. */
  favoritesTipDismissed: boolean;
  /** How many favourites the sidebar puts in a row. */
  favoritesPerRow: FavoritesPerRow;
  /** The user closed the card under the Library's list that offers to make Wren the default browser. */
  defaultBrowserCardDismissed: boolean;
  /** New versions of Wren download by themselves, to install as it restarts or quits. */
  automaticUpdates: boolean;
  /** Wren takes beta versions too. On by default in a Beta build. */
  betaUpdates: boolean;
  /** The build's channel: not a setting, and never changed. */
  channel: Channel;
  /** Wren sends which of its features are used, and its crashes. */
  shareUsageData: boolean;
  /** The ad blocker starts on in a profile made from now on; each profile's is turned on or off in Profiles after. */
  blockAdsInNewProfiles: boolean;
  /** Chromium's password manager, in every profile: off, it saves, fills and suggests no password; what is saved stays. */
  passwordManager: boolean;
  /** Chromium's autofill, in every profile: off, it saves, fills and suggests no address, payment method or value typed before; what is saved stays. */
  autofill: boolean;
  /** How a browser window is laid out. In a stack, it has no sidebar, and has a top bar. */
  layoutMode: LayoutMode;
  /** A gap is left round the page, between it and the window's edges; off, the page fills the window. */
  windowMargins: boolean;
  /** The window's top bar hides until its top edge is pointed at. Settings shows it only where the window has that bar: in a stack, and on Windows. */
  autoHideTopBar: boolean;
  /** How much rounder, in CSS pixels, the window's corners are than Wren expects on this platform, or less round below 0. */
  windowRadiusOffset: number;
  /** Where the page's address shows, and Chromium's bubbles hang off: atop the sidebar, or atop the page (each side's, in a split). In a stack it is always atop the page. */
  addressBar: AddressBar;
  /** The address bar atop the page takes the colour along the page's top; off, it has the space's light or dark look. */
  matchPageColour: boolean;
  /** Wren asks before tabs go to another profile's space, where they are made again without their history. */
  askBeforeProfileMove: boolean;
  /** A video being watched plays in Picture in Picture while its page is out of sight. */
  autoPictureInPicture: boolean;
  /** Where a link from another app opens. */
  linksFromApps: LinksFromApps;
};

/** The running app and the framework it loaded, for About. */
export type Versions = { app: string; runtime: string; chromium: string };
export type SettingsLink =
  | "chromium"
  | "extensions"
  | "chromeWebStore"
  | "releaseNotes"
  | "reportProblem"
  | "repository"
  | "uBlockOrigin"
  | "kagiBangs"
  | "sparkle"
  | "velopack"
  | "henrikRuscon"
  | "radianBrowser";
export type QuitWarning = { supported: boolean; on: boolean; managed: boolean };

export const settings = {
  versions: () => wren.invoke<Versions>("settings.versions"),
  quitWarning: () => wren.invoke<QuitWarning>("settings.quitWarning"),
  setQuitWarning: (on: boolean) => wren.invoke<null>("settings.setQuitWarning", on),
  onQuitWarningChanged: (listener: (warning: QuitWarning) => void) =>
    wren.on<QuitWarning>("settings.quitWarningChanged", listener),
  get: () => wren.invoke<Settings>("settings.get"),
  /** Sets what is given, and answers with every setting as it is now. */
  update: (change: Partial<Omit<Settings, "channel">>) => wren.invoke<Settings>("settings.update", change),
  /** A setting changed, in this window or another. */
  onChanged: (listener: (settings: Settings) => void) => wren.on<Settings>("settings.changed", listener),
  /** Opens the Settings window, or brings it forward (a browser window's page). */
  showWindow: () => wren.invoke<null>("settings.showWindow"),
  /** Opens a destination from the Settings window in a browser tab. */
  openLink: (link: SettingsLink) => wren.invoke<null>("settings.openLink", link)
};
