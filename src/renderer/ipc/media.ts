// What the window's tabs play, as the sidebar's media player draws it, and the
// calls that control it (src/main/ipc/media.rs). They take a tab of any of the
// window's spaces.

/** What a card asks of a tab's media. */
export type MediaAction = "play" | "pause" | "stop" | "previousTrack" | "nextTrack";

/** Where a tab's media is as the app sent it, in milliseconds. It moves on by `rate` times the time since. */
export type MediaPosition = {
  at: number;
  duration: number;
  rate: number;
  /** It may be sought (`media.seek`). */
  seekable: boolean;
};

/** What a tab plays, or has paused. */
export type TabMedia = {
  tab: number;
  /** The page's title for it, or else the page's own. */
  title: string;
  /** Empty if the page gives none. */
  artist: string;
  /** Where it comes from, such as the site. */
  source: string;
  /** The ID its artwork is served at (`artworkUrl`), or null for none. */
  artwork: string | null;
  playing: boolean;
  /** What the page lets a person do with it now. */
  actions: MediaAction[];
  /** Null if it isn't known, or the media has no end. */
  position: MediaPosition | null;
  /** Its video is in Picture in Picture. */
  pictureInPicture: boolean;
};

export const media = {
  /** What every tab of the window plays or has paused, on screen or not. */
  state: () => wren.invoke<TabMedia[]>("media.state"),
  onState: (listener: (media: TabMedia[]) => void) => wren.on<TabMedia[]>("media.state", listener),
  /** Asks for one of the media's `actions`; `onState` says what came of it. */
  control: (tab: number, action: MediaAction) => wren.invoke<null>("media.control", { tab, action }),
  /** Seeks to `to`, in milliseconds from the start. */
  seek: (tab: number, to: number) => wren.invoke<null>("media.seek", { tab, to: Math.round(to) }),
  /** Shows the tab, switching to its space if it is in another. */
  show: (tab: number) => wren.invoke<null>("media.show", tab)
};
