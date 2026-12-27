// The pages' side of the calls the main process answers and the messages it
// sends. Generated from the `contract!` of each file in src/main/ipc/ by
// scripts/generate/ipc.ts: change it there, and run `bun run codegen:ipc`.

import type { Link } from "./link";

/** Why some or all of a source's data could not be read yet. */
export type AccessNeeded = "fullDiskAccess" | "browserOpen";

/**
 * Another tab of one of the window's Browsers became active, the order of its
 * tabs as it was.
 */
export type ActiveChanged = {
  /** The space they are the tabs of, as `BrowserTabs.space`. */
  space: number | null;
  active: number | null;
};

/** The ad blocker in a profile, as Chromium has it. */
export type AdBlock = {
  enabled: boolean;
  /**
   * The user may turn it on or off: not while policy keeps it as it is,
   * nor while Chromium turned it off for a reason of its own.
   */
  canChange: boolean;
};

/** A profile's ad blocker as it is now: null while it has none. */
export type AdBlockChange = { profileId: string; adBlock: AdBlock | null };

/** A tab as the window draws it. */
export type BrowserTab = {
  id: number;
  title: string;
  url: string;
  /** Its favicon's icon ID (`iconUrl`), if it has one. */
  favicon: string | null;
  /**
   * Its page loads, from the start of a navigation to the page's load
   * event, while Chromium would show its spinner and Stop button. An
   * iframe that loads after the page has loaded doesn't count.
   */
  loading: boolean;
  /**
   * How far its page's load has got, in whole percent from 1 to 100 while
   * `loading`, and 0 otherwise.
   */
  progress: number;
  /**
   * Go Back does something: goes back in its history, or returns to the
   * tab that opened it (tabs/back.rs).
   */
  canGoBack: boolean;
  canGoForward: boolean;
  crashed: boolean;
  /** A native Sign in with Apple request is in progress for this page. */
  signingInWithApple: boolean;
  /** Its page captures a window or a screen. */
  capturingScreen: boolean;
  /** Something captures its page, such as a call it is shared to. */
  beingCaptured: boolean;
  /** Its page records from the camera. */
  camera: boolean;
  /** Its page records from the microphone. */
  microphone: boolean;
  /** Its page plays sound, or just did, muted or not. */
  audible: boolean;
  /** Its sound is muted. */
  muted: boolean;
  /** Its group's ID, if it is in one. */
  group: string | null;
  /** Its split's ID, if it is in one. */
  split: string | null;
  /**
   * The name of its row, which it shares with the tabs beside it in a
   * window laid out as a stack (tabs/rows.rs). No other layout reads it.
   */
  row: string;
  /**
   * How wide its page is in it, as a share of its room, once the user has
   * resized it.
   */
  width: number | null;
  /** Where the page draws it. */
  role: TabRole;
  /**
   * What a drag of it to another window names it by; the app renews it as
   * each drag ends (sidebar/items/carry.rs).
   */
  carry: string | null;
};

/**
 * The tabs of one of the window's Browsers, in its order, and which is
 * active.
 */
export type BrowserTabs = {
  /**
   * The Browser's ID, which names its side panel's element; none while
   * the window's space has no Browser.
   */
  browser: number | null;
  /**
   * The space they are the tabs of, so the page never shows them as
   * another's while it switches; a window on a profile's made-up one.
   */
  space: number | null;
  /**
   * They are the tabs of the place in front, which the window shows. The
   * page takes the last tabs said so as the window's, as they come
   * before the window says it is on their space.
   */
  front: boolean;
  tabs: Array<BrowserTab>;
  active: number | null;
  /** The tab whose page has the whole window, if one has. */
  fullScreen: number | null;
  /** The groups of `tabs`, in their order. */
  groups: Array<TabGroup>;
  /** The splits of `tabs`, in their order. */
  splits: Array<TabSplit>;
  /** The pins open in the Browser, each with its tabs. */
  links: Array<PinLink>;
  /** The peeks of `tabs`, in their order. */
  peeks: Array<Peek>;
};

/**
 * What the main menu asks of the canvas of a window laid out as a stack, one
 * way (-1) or the other (1): the row above or below, the tab before or after
 * in the active one's row, or its page narrower or wider.
 */
export type CanvasStep = { step: CanvasStepOf; by: number };

/** What a step on the canvas changes. */
export type CanvasStepOf = "row" | "tab" | "width";

/** The find open in the active tab, as the page's bar shows it. */
export type FindBar = {
  /** The string it looks for. */
  query: string;
  /**
   * The matches of it in the page, and the current one, from 1; 0 for
   * none current. Both -1 before a result for the string.
   */
  count: number;
  active: number;
  /** Chromium is still counting: the numbers may change. */
  counting: boolean;
};

/** A find opening, or asked for again while open. */
export type FindShown = {
  /**
   * The tab it is on: the bar shows with that tab only, not with the
   * other side of a split when that becomes the active one.
   */
  tab: number | null;
  /** The string the bar has: the page's selection, or the last one found. */
  query: string;
  /**
   * The user asked for it, and the field takes the keyboard; not so
   * when a tab with a find comes back, which opens it unasked.
   */
  focus: boolean;
};

/** One of Chromium's group colours, as the page has a colour for each. */
export type GroupColor = "grey" | "blue" | "red" | "yellow" | "green" | "pink" | "purple" | "cyan" | "orange";

/** A page Back or Forward leads to. */
export type HistoryPage = {
  /**
   * Its entry in the tab's history, as text: a u64, which a JS number
   * cannot hold. Null for the page of the tab that opened this one, which
   * `browser.back` returns to.
   */
  entry: string | null;
  title: string;
  url: string;
  /** Its favicon's icon ID (`iconUrl`), if it has one. */
  favicon: string | null;
};

/**
 * A rectangle, in points from the page's top left; it may reach beyond the
 * page.
 */
export type HoverRegion = { x: number; y: number; width: number; height: number };

/**
 * Where the pointer counts for one of them, in points from the page's top
 * left, as the page gives it.
 */
export type HoverRegions = {
  /** Where it brings it out. */
  reveal: Array<HoverRegion>;
  /** Where it keeps it out, once it is. */
  keep: Array<HoverRegion>;
  /**
   * Whether it comes out while a button is held, as the sidebar does for a
   * tab dragged to it.
   */
  revealWhilePressed: boolean;
  /**
   * Whether it is out for something other than the pointer, as a sidebar
   * docked, or held out by what it opened, is.
   */
  out: boolean;
};

export type Landing = { kind: "this" } | { kind: "existing"; id: string } | { kind: "new"; name: string };

/**
 * Where Windows' layered Snap Layouts maximise overlay goes, in the client
 * area's logical DIPs.
 */
export type MaximizeButtonRect = { x: number; y: number; width: number; height: number };

/** What a card asks of a tab's media. */
export type MediaAction = "play" | "pause" | "stop" | "previousTrack" | "nextTrack";

/**
 * Where a tab's media is as this is sent, in milliseconds. It moves on by
 * `rate` times the time since.
 */
export type MediaPosition = {
  at: number;
  duration: number;
  rate: number;
  /** It may be sought (`media.seek`). */
  seekable: boolean;
};

/** Where the page is. */
export type MigrateContext = {
  /** Its tab is incognito, where nothing is brought over. */
  incognito: boolean;
  /** The profile its tab is in; an incognito tab's original. */
  profile: WrenProfile | null;
  /** Every profile there is, which the user's other profiles may land in. */
  profiles: Array<WrenProfile>;
};

/** What the user chose to bring over. */
export type MigratePlan = {
  source: string;
  profiles: Array<PlanProfile>;
  things: Array<Thing>;
  /** The extensions chosen, by ID. */
  extensions: Array<string>;
};

/**
 * The run, as the page shows it: one at a time, kept by the app, not the
 * page.
 */
export type MigrateRun = {
  source: string;
  things: Array<ThingProgress>;
  /** Every thing has landed or failed. */
  finished: boolean;
  /**
   * It stopped before bringing anything: the source could not be read,
   * or a profile could not be opened or made.
   */
  stopped: boolean;
};

/**
 * A browser installed with a real profile, as the page lists it; or one
 * whose profiles macOS keeps from Wren, with none until the user allows it.
 */
export type MigrateSource = {
  id: string;
  name: string;
  /** Its app's icon's ID (`iconUrl`). */
  icon: string;
  /** It keeps spaces, with their pinned tabs, which come over as Wren's. */
  keepsSpaces: boolean;
  profiles: Array<SourceProfile>;
  /** Why its profiles could not be read. */
  access?: AccessNeeded;
};

/** Where one thing of a run is. */
export type MigrateStage = "waiting" | "flying" | "landed" | "failed";

/**
 * Where a page of a tab's history opens: in the tab, or in a copy of it
 * after it, shown or behind the active tab.
 */
export type OpenIn = "current" | "new-tab" | "background-tab";

/**
 * A peek, drawn in front of `behind`, the tab that opened it, until it is
 * closed, expanded or split.
 */
export type Peek = {
  tab: number;
  behind: number;
  /**
   * Where the pointer was over the window's page as it came, in points from
   * its top left, which it grows out of; null if it was beyond the page.
   */
  from: [number, number] | null;
};

/**
 * A pin open in the Browser: its tab, or a split pin's two, and whether
 * each is away from the pin's page.
 */
export type PinLink = { pin: number; tabs: Array<number>; away: Array<boolean> };

/** A source's profile the user chose, and where it lands. */
export type PlanProfile = { id: string; landing: Landing };

/** One of a source's real profiles. */
export type SourceProfile = {
  id: string;
  name: string;
  /**
   * Where it lands unless the user says otherwise: a new profile of its
   * name, or the one it came into before.
   */
  landing: Landing;
  /** Its picture's ID (`iconUrl`), if it has one. */
  picture?: string;
};

/** How many spaces a source keeps, and their pins. */
export type SpaceCount = {
  spaces: number;
  /** Pins, the favourites and those in folders too. */
  pins: number;
};

/** An extension of the source's from the Chrome Web Store. */
export type StoreExtension = {
  id: string;
  name: string;
  /** Its icon's ID (`iconUrl`); empty if it has none. */
  icon: string;
  /** It is on in the source, so it is chosen to start with. */
  enabled: boolean;
};

/**
 * What a profile has, as the page takes it: a thing it has none of is
 * left out.
 */
export type Survey = {
  spaces?: SurveyedSpaces;
  bookmarks?: number;
  /** Pages visited in the past 90 days. */
  history?: number;
  /** Sites signed in to. */
  cookies?: number;
  extensions?: Array<StoreExtension>;
  /** Why the rest could not be read. */
  access?: AccessNeeded;
};

/** A profile's spaces as the page takes them. */
export type SurveyedSpaces = "locked" | SpaceCount;

/** A tab group, as the sidebar heads its tabs. */
export type TabGroup = {
  id: string;
  /** "" for an untitled group. */
  title: string;
  color: GroupColor;
  collapsed: boolean;
  /**
   * What a drag of it to another window names it by; the app renews it as
   * each drag ends (sidebar/items/carry.rs).
   */
  carry: string | null;
};

/** Why a tab ignores input. Each is held and let go on its own. */
export type TabInputLock = "dialog";

/** What a tab plays, or has paused. */
export type TabMedia = {
  tab: number;
  /** The page's title for it, or else the page's own. */
  title: string;
  /** Empty if the page gives none. */
  artist: string;
  /** Where it comes from, such as the site. */
  source: string;
  /** The ID its artwork is served at (`artworkUrl`), if it has any. */
  artwork: string | null;
  playing: boolean;
  /** What the page lets a person do with it now. */
  actions: Array<MediaAction>;
  /** Where it is, unless that isn't known or it has no end. */
  position: MediaPosition | null;
  /** Its video is in Picture in Picture. */
  pictureInPicture: boolean;
};

/**
 * Where a tab is moved to: right before `beside`, or `after` it, in its row;
 * or `alone`, in a row of its own above that or below it.
 */
export type TabMove = { beside: number; after: boolean; alone: boolean };

/** A new picture of a tab's page. */
export type TabPreviewChanged = {
  tab: number;
  /** The ID it is served at (`previewUrl`). */
  preview: string;
};

/**
 * Where the page draws a tab, from what the tab is (tabs/roles.rs): in the
 * sidebar's list, on the row of the pin it is open for (`PinLink`), in front
 * of another tab, its favicon on that tab's row (`Peek`), or nowhere. A
 * hidden one is the placeholder, which stands in while the Browser has no
 * tabs, or a tab closing for a pin that has gone. Every tab is listed unless
 * its role says otherwise, so none is left out of the list by mistake.
 */
export type TabRole = "listed" | "pin" | "peek" | "hidden";

/** Two tabs shown side by side, or one above the other, as one. */
export type TabSplit = {
  id: string;
  /** The left or top tab's ID. */
  first: number;
  second: number;
  /** The first tab's share, between 0 and 1. */
  ratio: number;
  /** One above the other. */
  stacked: boolean;
};

/**
 * The address of the link under the pointer in a tab's page, or of the
 * link with the keyboard, which the page shows over it; null for none.
 */
export type TabStatus = { tab: number; link: string | null };

/** The colour along the top of a tab's page. */
export type TabTopColour = {
  tab: number;
  /** As "#rrggbb". */
  colour: string;
};

/**
 * Tabs of one of the window's Browsers whose fields changed, each whole, and
 * its open pins, which a tab's address changes (`PinLink.away`).
 */
export type TabsChanged = {
  /** The space they are the tabs of, as `BrowserTabs.space`. */
  space: number | null;
  tabs: Array<BrowserTab>;
  links: Array<PinLink>;
};

export type Thing = "spaces" | "bookmarks" | "history" | "cookies" | "extensions";

/** How far one thing has come. */
export type ThingProgress = {
  thing: Thing;
  state: MigrateStage;
  done: number;
  total: number;
  /** What the user should know: why it failed, or what was left out. */
  note?: string;
};

/** Which way from the page a tab is on. */
export type Way = "back" | "forward";

/**
 * What makes a window a Mini Wren, for a page's popup, an extension's
 * popup window, an installed app's window, a link from another app or New
 * Mini Wren, drawn with a toolbar and no sidebar (pages/ui/mini-wren.tsx).
 * The page reads it (`appWindow.miniWren`).
 */
export type WindowMiniWren = {
  /**
   * The space it was opened from, whose colour its accents are, and
   * where what it opens goes.
   */
  space: number | null;
  /**
   * Whether its toolbar shows its page's address, which opens the
   * omnibox for it, with page info: Chrome gives a page's popup a
   * location bar, and the rest only a title.
   */
  address: boolean;
};

/**
 * The profile a window shows, rather than spaces: its ID, or its
 * off-the-record side.
 */
export type WindowProfile = { id: string; offTheRecord: boolean };

/**
 * The space a window is on, or that it is on none while the user makes one.
 * In one message, so the page never draws a window between the two.
 */
export type WindowSpace = { kind: "space"; id: number } | { kind: "newSpace" };

/** A profile of the user's in Wren. */
export type WrenProfile = { id: string; name: string };

export const adBlock = {
  /**
   * The profile's ad blocker, or null while it has none (it installs as the
   * profile first loads). A profile with no window is loaded to be asked.
   */
  get: (profileId: string) => wren.invoke<AdBlock | null>("adBlock.get", { profileId }),
  /**
   * Turns it on or off, and answers with it after. Fails while it can't be
   * changed.
   */
  set: (profileId: string, enabled: boolean) => wren.invoke<AdBlock | null>("adBlock.set", { profileId, enabled }),
  /**
   * A profile's ad blocker changed, here, in another window, or on
   * Chromium's extensions page.
   */
  onChanged: (listener: (value: AdBlockChange) => void) => wren.on<AdBlockChange>("adBlock.changed", listener)
};

export const appWindow = {
  /**
   * Shows the window, once the page has drawn what it shows. Until then it
   * is hidden; later calls do nothing.
   */
  show: () => wren.invoke<null>("appWindow.show", {}),
  /**
   * What makes the window a Mini Wren; null for a browser window. It never
   * changes.
   */
  miniWren: () => wren.invoke<WindowMiniWren | null>("appWindow.miniWren", {}),
  /**
   * Moves a Mini Wren's page to a new tab of a window the user browses in,
   * in `space`, or with none, the space the app picks. A page of its own
   * profile does not load again; one of another is made again there, once
   * the user says it may (`profileMove`). That window comes forward, and
   * the Mini Wren closes. Fails for a window that is no Mini Wren, one on
   * the New Tab page, or a private page sent to another profile.
   */
  openAsTab: (space: number | null) => wren.invoke<null>("appWindow.openAsTab", { space }),
  /**
   * Whether the window is a Mini Wren on the New Tab page, drawn as the
   * omnibox alone, filling the window. The window has no buttons, and
   * closes as it goes out of use. False for a browser window.
   */
  newTabPage: () => wren.invoke<boolean>("appWindow.newTabPage", {}),
  onNewTabPage: (listener: (value: boolean) => void) => wren.on<boolean>("appWindow.newTabPage", listener),
  /** Closes the window, as its close button does. */
  close: () => wren.invoke<null>("appWindow.close", {}),
  /** Minimises the window. */
  minimize: () => wren.invoke<null>("appWindow.minimize", {}),
  /** Maximises the window, or restores it if already maximised. */
  maximize: () => wren.invoke<null>("appWindow.maximize", {}),
  /** Whether the window is maximised, which on macOS is zoomed. */
  maximized: () => wren.invoke<boolean>("appWindow.maximized", {}),
  onMaximized: (listener: (value: boolean) => void) => wren.on<boolean>("appWindow.maximized", listener),
  /**
   * Positions Windows' layered HTMAXBUTTON overlay for Snap Layouts, or
   * hides it for null.
   */
  setMaximizeButton: (rect: MaximizeButtonRect | null) => wren.invoke<null>("appWindow.setMaximizeButton", { rect }),
  /** Whether the pointer is over Windows' layered maximise button overlay. */
  maximizeHovered: () => wren.invoke<boolean>("appWindow.maximizeHovered", {}),
  onMaximizeHovered: (listener: (value: boolean) => void) => wren.on<boolean>("appWindow.maximizeHovered", listener),
  /**
   * Shows the native Win32 window system menu at client coordinates, in
   * logical DIPs.
   */
  showSystemMenu: (x: number, y: number) => wren.invoke<null>("appWindow.showSystemMenu", { x, y }),
  /**
   * Where the pointer brings out the top bar that hides by itself, and
   * keeps it out, as `sidebar.setHoverRegions` does for the sidebar.
   * Answers whether it is over now; `onTopBarHovered` says when that
   * changes.
   */
  setTopBarRegions: (regions: HoverRegions) => wren.invoke<boolean>("appWindow.setTopBarRegions", { regions }),
  onTopBarHovered: (listener: (value: boolean) => void) => wren.on<boolean>("appWindow.topBarHovered", listener),
  /**
   * Takes the keyboard from the tab that has it, for a field the user did
   * not press into.
   */
  takeKeyboard: () => wren.invoke<null>("appWindow.takeKeyboard", {}),
  /** Gives the keyboard back to the active tab's page. */
  giveBackKeyboard: () => wren.invoke<null>("appWindow.giveBackKeyboard", {}),
  /**
   * Whether the window is in use: main, or under a sheet or bubble of its
   * own.
   */
  active: () => wren.invoke<boolean>("appWindow.active", {}),
  onActive: (listener: (value: boolean) => void) => wren.on<boolean>("appWindow.active", listener),
  /**
   * Whether one of Chromium's dialogs over the window, such as an
   * extension's install prompt, blocks it as Chrome blocks its window.
   */
  blocked: () => wren.invoke<boolean>("appWindow.blocked", {}),
  onBlocked: (listener: (value: boolean) => void) => wren.on<boolean>("appWindow.blocked", listener),
  /**
   * Holds `lock` on the window's tabs, or lets it go. They ignore input
   * while any lock is held.
   */
  lockTabInput: (lock: TabInputLock, held: boolean) => wren.invoke<null>("appWindow.lockTabInput", { lock, held }),
  /**
   * Whether the window's space has an active tab, as the app knows it now.
   * The tabs the page was told can be behind: a window opened for links
   * shows its Browser with only its placeholder, then opens them.
   */
  hasActiveTab: () => wren.invoke<boolean>("appWindow.hasActiveTab", {}),
  /**
   * The space the window shows; null while it waits for its first Browser,
   * or shows a profile.
   */
  space: () => wren.invoke<WindowSpace | null>("appWindow.space", {}),
  onSpace: (listener: (value: WindowSpace | null) => void) => wren.on<WindowSpace | null>("appWindow.space", listener),
  /**
   * The profile the window shows, which it never switches from; null for a
   * window of spaces.
   */
  profile: () => wren.invoke<WindowProfile | null>("appWindow.profile", {}),
  onProfile: (listener: (value: WindowProfile | null) => void) =>
    wren.on<WindowProfile | null>("appWindow.profile", listener),
  /**
   * Brings a space forward: its tabs, or the space empty until one is
   * opened. Fails if the space is gone.
   */
  showSpace: (space: number) => wren.invoke<null>("appWindow.showSpace", { space }),
  /**
   * Puts the window on no space, for the user to make one. Fails for a
   * window not on a space.
   */
  startNewSpace: () => wren.invoke<null>("appWindow.startNewSpace", {}),
  /**
   * Brings the window back to the space it left to make one, or the one
   * used last if that is gone.
   */
  cancelNewSpace: () => wren.invoke<null>("appWindow.cancelNewSpace", {}),
  /**
   * The user chose a space from the main menu, for the page to bring
   * forward as a press would.
   */
  onChooseSpace: (listener: (value: number) => void) => wren.on<number>("appWindow.chooseSpace", listener),
  /** Whether the window is full screen, or going to be. */
  fullScreen: () => wren.invoke<boolean>("appWindow.fullScreen", {}),
  onFullScreen: (listener: (value: boolean) => void) => wren.on<boolean>("appWindow.fullScreen", listener),
  /**
   * Draws the window itself dark or light, as the page's colours are: the
   * blur behind the page, and the window's buttons. What AppKit draws over
   * the window (menus, sheets) stays as the system is.
   */
  setDark: (dark: boolean) => wren.invoke<null>("appWindow.setDark", { dark }),
  /**
   * Puts the close, minimise and zoom buttons with the close button's top
   * left at `at`, in points, or hides them for null. A no-op on platforms
   * without movable native window buttons.
   */
  setButtons: (at: [number, number] | null) => wren.invoke<null>("appWindow.setButtons", { at }),
  /** The colour the user chose for the system's controls, as #rrggbb. */
  accentColour: () => wren.invoke<string>("appWindow.accentColour", {}),
  /**
   * The user chose another; only a window whose part watches it hears this
   * (the Settings window's).
   */
  onAccentColour: (listener: (value: string) => void) => wren.on<string>("appWindow.accentColour", listener)
};

export const browser = {
  /** The address of the link under the pointer in a tab's page, or null. */
  status: (id: number) => wren.invoke<string | null>("browser.status", { id }),
  /**
   * Hears a tab's link under the pointer change; a tab its Browser does not
   * show has none.
   */
  onStatus: (listener: (value: TabStatus) => void) => wren.on<TabStatus>("browser.status", listener),
  /** A tab on an address, at the top. */
  open: (url: string) => wren.invoke<null>("browser.open", { url }),
  /** Puts the active tab's address on the clipboard. */
  copyLink: () => wren.invoke<null>("browser.copyLink", {}),
  activate: (id: number) => wren.invoke<null>("browser.activate", { id }),
  /**
   * The tab used last before tab `id`, of those shown as tabs, not a peek;
   * null if it is the only one.
   */
  usedBefore: (id: number) => wren.invoke<number | null>("browser.usedBefore", { id }),
  /**
   * A picture of the tab's page as the app has it now: the ID it is served
   * at (`previewUrl`), or null for none. One that may be out of date, or
   * none, is taken again, and `onPreviewChanged` says once it is.
   */
  preview: (id: number) => wren.invoke<string | null>("browser.preview", { id }),
  /** A new picture of a tab's page, taken as `preview` asked. */
  onPreviewChanged: (listener: (value: TabPreviewChanged) => void) =>
    wren.on<TabPreviewChanged>("browser.previewChanged", listener),
  /**
   * Follows the colour along the top of the tab's page, or stops;
   * `onTopColour` says it, soon after and as it changes.
   */
  followTopColour: (id: number, follow: boolean) => wren.invoke<null>("browser.followTopColour", { id, follow }),
  onTopColour: (listener: (value: TabTopColour) => void) => wren.on<TabTopColour>("browser.topColour", listener),
  close: (id: number) => wren.invoke<null>("browser.close", { id }),
  /**
   * Closes the tab and the other of its split, if it is in one: its row,
   * which closes whole or not at all.
   */
  closeRow: (id: number) => wren.invoke<null>("browser.closeRow", { id }),
  /**
   * Closes the list's tabs but the active one, or the active one when it is
   * the only one; the pins stay.
   */
  clear: () => wren.invoke<null>("browser.clear", {}),
  setMuted: (id: number, muted: boolean) => wren.invoke<null>("browser.setMuted", { id, muted }),
  /**
   * Back, forward, reload and stop act on the active tab. Back with nothing
   * to go back to closes the tab and returns to the tab that opened it.
   */
  back: () => wren.invoke<null>("browser.back", {}),
  forward: () => wren.invoke<null>("browser.forward", {}),
  /**
   * The pages back or forward from the one tab `id` is on, the nearest
   * first.
   */
  history: (id: number, way: Way) => wren.invoke<Array<HistoryPage>>("browser.history", { id, way }),
  /**
   * Goes to an entry of tab `id`'s history, or opens it as `openIn` says. A
   * Mini Wren always goes there itself.
   */
  goTo: (id: number, entry: string, openIn: OpenIn) => wren.invoke<null>("browser.goTo", { id, entry, openIn }),
  reload: () => wren.invoke<null>("browser.reload", {}),
  stop: () => wren.invoke<null>("browser.stop", {})
};

export const canvas = {
  /** The main menu asks for a step. */
  onStep: (listener: (value: CanvasStep) => void) => wren.on<CanvasStep>("canvas.step", listener),
  /**
   * How wide a tab's page is, as a share of the canvas's room, which the
   * app keeps with its row.
   */
  setWidth: (tab: number, width: number) => wren.invoke<null>("canvas.setWidth", { tab, width }),
  /** Moves a tab among the rows, its split with it. */
  move: (tab: number, to: TabMove) => wren.invoke<null>("canvas.move", { tab, to })
};

export const find = {
  /**
   * The find open in the active tab, or null while none is. Chromium
   * decides when one opens, and when it ends.
   */
  state: () => wren.invoke<FindBar | null>("find.state", {}),
  /** The find opened, ended, or changed: its string, or its matches. */
  onState: (listener: (value: FindBar | null) => void) => wren.on<FindBar | null>("find.state", listener),
  /**
   * A find opened (⌘F, Find Next), or was asked for again while open.
   * Heard before `onState` has the bar.
   */
  onShow: (listener: (value: FindShown) => void) => wren.on<FindShown>("find.show", listener),
  /**
   * As typing in Chrome's bar: its matches are counted and highlighted, and
   * the first after the current one becomes current. "" clears them.
   */
  set: (text: string) => wren.invoke<null>("find.set", { text }),
  /** To the next match or the previous one, wrapping at the ends. */
  step: (backwards: boolean) => wren.invoke<null>("find.step", { backwards }),
  /**
   * Ends the find, the current match left selected, and gives the active
   * tab's page the keyboard back. `activate` clicks the match, a link, as
   * Control-Return does.
   */
  end: (activate: boolean) => wren.invoke<null>("find.end", { activate })
};

export const groups = {
  /** Collapses an open group, or opens a collapsed one. */
  toggle: (id: string) => wren.invoke<null>("groups.toggle", { id }),
  rename: (id: string, title: string) => wren.invoke<null>("groups.rename", { id, title })
};

export const media = {
  /** What every tab of the window plays or has paused, on screen or not. */
  state: () => wren.invoke<Array<TabMedia>>("media.state", {}),
  /** What they play changed: the whole list again. */
  onState: (listener: (value: Array<TabMedia>) => void) => wren.on<Array<TabMedia>>("media.state", listener),
  /** Asks for one of the media's `actions`; `onState` says what came of it. */
  control: (tab: number, action: MediaAction) => wren.invoke<null>("media.control", { tab, action }),
  /** Seeks to `to`, in whole milliseconds from the start. */
  seek: (tab: number, to: number) => wren.invoke<null>("media.seek", { tab, to }),
  /** Shows the tab, switching to its space if it is in another. */
  show: (tab: number) => wren.invoke<null>("media.show", { tab })
};

/** `migrate`'s calls, made through `link`. */
export const migrateCalls = (link: Link) => ({
  /** Where the page is. */
  context: () => link.invoke<MigrateContext>("migrate.context", {}),
  /**
   * The browsers installed that have a real profile, or whose profiles
   * macOS keeps from Wren, by name.
   */
  sources: () => link.invoke<Array<MigrateSource>>("migrate.sources", {}),
  /** What one of a source's profiles has. */
  survey: (source: string, profile: string) => link.invoke<Survey>("migrate.survey", { source, profile }),
  /** Starts bringing it over; it fails while another run is going. */
  start: (plan: MigratePlan) => link.invoke<MigrateRun>("migrate.start", { plan }),
  /** The run going or last finished, if there is one. */
  run: () => link.invoke<MigrateRun | null>("migrate.run", {}),
  /** The run moved on. */
  onProgress: (listener: (value: MigrateRun) => void) => link.on<MigrateRun>("migrate.progress", listener),
  /**
   * Opens the system's settings where the user lets Wren read what macOS
   * keeps from it.
   */
  openAccessSettings: () => link.invoke<null>("migrate.openAccessSettings", {})
});

export type MigrateCalls = ReturnType<typeof migrateCalls>;

export const splits = {
  /** The first tab's share, as the divider is dragged and once it is let go. */
  setRatio: (id: string, ratio: number, dragging: boolean) =>
    wren.invoke<null>("splits.setRatio", { id, ratio, dragging })
};

export const tabs = {
  /**
   * The tabs of each of the window's Browsers, and none for its place in
   * front if that has no Browser and none on the way.
   */
  list: () => wren.invoke<Array<BrowserTabs>>("tabs.list", {}),
  /** Hears one Browser's tabs again, as their structure or order changes. */
  onList: (listener: (value: BrowserTabs) => void) => wren.on<BrowserTabs>("tabs.list", listener),
  /** Hears tabs whose fields changed. */
  onChanged: (listener: (value: TabsChanged) => void) => wren.on<TabsChanged>("tabs.changed", listener),
  /** Hears another tab become active. */
  onActive: (listener: (value: ActiveChanged) => void) => wren.on<ActiveChanged>("tabs.active", listener)
};
